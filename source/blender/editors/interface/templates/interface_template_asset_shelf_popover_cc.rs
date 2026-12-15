//! Asset-shelf popover template: sizing/context logic and invoke
//! gating over stand-in layout/registry types.
pub const ORIGINAL_PATH: &str =
    "source/blender/editors/interface/templates/interface_template_asset_shelf_popover.cc";
pub const ORIGINAL_LINES: u32 = 102;
pub const STATUS: &str =
    "written-partial: actual popover region creation, asset library fetching";

pub const POPOVER_PANEL_IDNAME: &str = "ASSETSHELF_PT_popover_panel";
pub const CONTEXT_KEY: &str = "asset_shelf_idname";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layout {
    pub context_strings: Vec<(String, String)>,
    pub scale_x: Option<f32>,
    pub scale_y: Option<f32>,
    pub ui_units_x: Option<f32>,
    pub popover: Option<(String, String, i32)>, // panel, name, icon
    pub preview_icon: bool,
    pub hover_open_disabled: bool,
    pub warnings: Vec<String>,
    pub reports: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegionKind {
    Header,
    Footer,
    Window,
    Other,
}
impl RegionKind {
    pub fn is_header_any(&self) -> bool {
        matches!(self, RegionKind::Header | RegionKind::Footer)
    }
}

#[derive(Clone, Debug, Default)]
pub struct AssetShelfRegistry {
    pub shelf_ids: Vec<String>,
    pub panel_type_registered: bool,
    /// Shelves whose poll passes for popup use.
    pub poll_ok: Vec<String>,
    pub fetched: Vec<String>,
}
impl AssetShelfRegistry {
    pub fn type_find(&self, idname: &str) -> bool {
        self.shelf_ids.iter().any(|s| s == idname)
    }
    pub fn type_poll_for_popup(&self, idname: &str) -> bool {
        self.type_find(idname) && self.poll_ok.iter().any(|s| s == idname)
    }
    pub fn ensure_library_fetched(&mut self, idname: &str) {
        if !self.fetched.iter().any(|s| s == idname) {
            self.fetched.push(idname.to_string());
        }
    }
}

/// `template_asset_shelf_popover`.
pub fn template_asset_shelf_popover(
    layout: &mut Layout,
    registry: &mut AssetShelfRegistry,
    region: RegionKind,
    asset_shelf_id: &str,
    name: &str,
    icon: i32,
) -> bool {
    if !registry.type_find(asset_shelf_id) {
        layout
            .warnings
            .push(format!("Asset shelf type not found: {asset_shelf_id}"));
        return false;
    }
    let use_big_size = !region.is_header_any();
    let use_preview_icon = use_big_size;
    layout
        .context_strings
        .push((CONTEXT_KEY.to_string(), asset_shelf_id.to_string()));
    if use_big_size {
        layout.scale_x = Some(6.0);
        layout.scale_y = Some(6.0);
    } else {
        layout.ui_units_x = Some(if name.is_empty() { 1.6 } else { 7.0 });
    }
    registry.ensure_library_fetched(asset_shelf_id);
    layout.popover = Some((
        POPOVER_PANEL_IDNAME.to_string(),
        name.to_string(),
        icon,
    ));
    if use_preview_icon {
        layout.preview_icon = true;
        // Avoid spawning the popover unintentionally on hover.
        layout.hover_open_disabled = true;
    }
    true
}

/// `asset_shelf_popover_invoke`. On success returns the context
/// string the popover layout must set before drawing the panel.
pub fn asset_shelf_popover_invoke(
    registry: &AssetShelfRegistry,
    asset_shelf_idname: &str,
    reports: &mut Vec<String>,
) -> Option<(String, String)> {
    if !registry.type_poll_for_popup(asset_shelf_idname) {
        return None;
    }
    if !registry.panel_type_registered {
        reports.push("Asset shelf popover panel type not found".to_string());
        return None;
    }
    // Panel poll intentionally skipped: shelf type was polled above.
    Some((CONTEXT_KEY.to_string(), asset_shelf_idname.to_string()))
}

/// `asset_shelf_idname_from_button_context`.
pub fn asset_shelf_idname_from_button_context<'a>(
    context: &'a [(String, String)],
) -> Option<&'a str> {
    context
        .iter()
        .find(|(k, _)| k == CONTEXT_KEY)
        .map(|(_, v)| v.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn registry() -> AssetShelfRegistry {
        AssetShelfRegistry {
            shelf_ids: vec!["shelf_a".into()],
            panel_type_registered: true,
            poll_ok: vec!["shelf_a".into()],
            fetched: vec![],
        }
    }
    #[test]
    fn big_size_outside_header() {
        let mut layout = Layout::default();
        let mut reg = registry();
        assert!(template_asset_shelf_popover(
            &mut layout,
            &mut reg,
            RegionKind::Window,
            "shelf_a",
            "Brushes",
            42
        ));
        assert_eq!(layout.scale_x, Some(6.0));
        assert!(layout.preview_icon && layout.hover_open_disabled);
        assert_eq!(reg.fetched, vec!["shelf_a".to_string()]);
        assert_eq!(
            asset_shelf_idname_from_button_context(&layout.context_strings),
            Some("shelf_a")
        );
    }
    #[test]
    fn header_sizing_and_missing_shelf() {
        let mut layout = Layout::default();
        let mut reg = registry();
        assert!(template_asset_shelf_popover(
            &mut layout,
            &mut reg,
            RegionKind::Header,
            "shelf_a",
            "",
            1
        ));
        assert_eq!(layout.ui_units_x, Some(1.6));
        assert!(!layout.preview_icon);
        assert!(!template_asset_shelf_popover(
            &mut layout,
            &mut reg,
            RegionKind::Window,
            "nope",
            "x",
            1
        ));
        assert_eq!(layout.warnings.len(), 1);
    }
    #[test]
    fn invoke_gates() {
        let mut reg = registry();
        let mut reports = Vec::new();
        assert!(asset_shelf_popover_invoke(&reg, "shelf_a", &mut reports).is_some());
        assert!(asset_shelf_popover_invoke(&reg, "nope", &mut reports).is_none());
        reg.panel_type_registered = false;
        assert!(asset_shelf_popover_invoke(&reg, "shelf_a", &mut reports).is_none());
        assert_eq!(reports.len(), 1);
    }
}
