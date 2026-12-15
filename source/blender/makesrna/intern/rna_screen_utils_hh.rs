//! Port of `source/blender/makesrna/intern/rna_screen_utils.hh`.
//!
//! The header only declares the panel-category helpers shared between the
//! screen RNA definitions and other RNA files (guarded by `RNA_RUNTIME`).
//! The declarations are modelled here over a local region stand-in with the
//! same semantics as their definitions in `rna_screen.cc`.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_screen_utils.hh";
pub const ORIGINAL_LINES: usize = 24;
pub const STATUS: &str = "written";

/// Minimal region stand-in carrying panel-category state.
#[derive(Debug, Clone, Default)]
pub struct ARegion {
    /// Category idnames in display order; empty means unsupported.
    pub panel_categories: Vec<String>,
    /// Idname of the active category, if any.
    pub active_category: Option<String>,
}

impl ARegion {
    pub fn has_panel_categories(&self) -> bool {
        !self.panel_categories.is_empty()
    }
}

/// `rna_region_active_panel_category_get`: index of the active category,
/// or -1 when the region has no categories / no active entry.
pub fn rna_region_active_panel_category_get(region: &ARegion) -> i32 {
    let Some(active) = &region.active_category else { return -1 };
    region
        .panel_categories
        .iter()
        .position(|c| c == active)
        .map(|i| i as i32)
        .unwrap_or(-1)
}

/// `rna_region_active_panel_category_set`: activate by index; out-of-range
/// indices leave the region unchanged.
pub fn rna_region_active_panel_category_set(region: &mut ARegion, value: i32) {
    if value >= 0 && (value as usize) < region.panel_categories.len() {
        region.active_category = Some(region.panel_categories[value as usize].clone());
    }
}

/// One generated enum entry for the active-panel-category property.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelCategoryItem {
    pub value: i64,
    pub identifier: String,
    pub name: String,
    pub description: String,
}

/// `rna_region_active_panel_category_itemf`: the single UNSUPPORTED entry
/// when categories are absent, otherwise one item per category.
pub fn rna_region_active_panel_category_itemf(region: &ARegion) -> Vec<PanelCategoryItem> {
    if !region.has_panel_categories() {
        return vec![PanelCategoryItem {
            value: -1,
            identifier: "UNSUPPORTED".to_string(),
            name: "Not Supported".to_string(),
            description: "This region does not support panel categories".to_string(),
        }];
    }
    region
        .panel_categories
        .iter()
        .enumerate()
        .map(|(i, c)| PanelCategoryItem {
            value: i as i64,
            identifier: c.clone(),
            name: c.clone(),
            description: String::new(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsupported_region() {
        let region = ARegion::default();
        assert_eq!(rna_region_active_panel_category_get(&region), -1);
        let items = rna_region_active_panel_category_itemf(&region);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].identifier, "UNSUPPORTED");
    }

    #[test]
    fn round_trip() {
        let mut region = ARegion {
            panel_categories: vec!["Tool".into(), "View".into()],
            active_category: None,
        };
        rna_region_active_panel_category_set(&mut region, 1);
        assert_eq!(rna_region_active_panel_category_get(&region), 1);
        rna_region_active_panel_category_set(&mut region, 9);
        assert_eq!(rna_region_active_panel_category_get(&region), 1);
        assert_eq!(rna_region_active_panel_category_itemf(&region)[0].identifier, "Tool");
    }
}
