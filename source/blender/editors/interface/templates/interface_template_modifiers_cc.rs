//! Interface template: `interface_template_modifiers.cc` (upstream Blender, commit 7d892b4e).
//! Rust conversion over self-contained stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/templates/interface_template_modifiers.cc";
pub const ORIGINAL_LINES: u32 = 85;
pub const STATUS: &str = "written";

//! Instanced-panel template for Modifier stack. Active object's modifier stack; modifiers without panel_register are skipped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Modifier { pub name: String, pub type_id: u32, pub has_panel: bool }
impl Modifier {
    pub fn new(name: &str, type_id: u32, has_panel: bool) -> Self {
        Self { name: name.into(), type_id, has_panel } }
    /// Panel idname derived from the type (panel_id callback).
    pub fn panel_id(&self) -> String { format!("MODIFIER_PT_{}", self.type_id) }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Panel { pub idname: String, pub instanced: bool, pub custom_data: Option<String> }
impl Panel { pub fn instanced(idname: &str, data: String) -> Self {
    Self { idname: idname.into(), instanced: true, custom_data: Some(data) } } }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyncAction { Rebuild, UpdatePointers }
/// panel_list_matches_data: instanced panel idnames, in order, must equal
/// the panel idnames of items that register a panel.
pub fn panels_match(panels: &[Panel], items: &[Modifier]) -> bool {
    let want: Vec<String> = items.iter().filter(|i| i.has_panel).map(|i| i.panel_id()).collect();
    let have: Vec<&str> = panels.iter().filter(|p| p.instanced).map(|p| p.idname.as_str()).collect();
    want.len() == have.len() && want.iter().zip(&have).all(|(a, b)| a == b)
}
fn custom_data(owner: &str, item: &Modifier) -> String {
    format!("{owner}:Modifier:{}", item.name) }
/// template entry: rebuild instanced panels when the stack shape changed,
/// otherwise only refresh custom-data pointers (skipping non-instanced).
pub fn sync_panels(owner: &str, panels: &mut Vec<Panel>, items: &[Modifier]) -> SyncAction {
    if !panels_match(panels, items) {
        panels.retain(|p| !p.instanced);
        for item in items.iter().filter(|i| i.has_panel) {
            panels.push(Panel::instanced(&item.panel_id(), custom_data(owner, item)));
        }
        SyncAction::Rebuild
    } else {
        let mut iter = panels.iter_mut().filter(|p| p.instanced);
        for item in items.iter().filter(|i| i.has_panel) {
            if let Some(panel) = iter.next() { panel.custom_data = Some(custom_data(owner, item)); }
        }
        SyncAction::UpdatePointers
    }
}
/// Modifier type names commonly registering panels (definition table).
pub const PANEL_MODIFIER_TYPES: &[&str] = &["Subdivision", "Bevel", "Mirror", "Array", "Solidify", "Boolean", "Decimate", "Remesh"];

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn rebuild_then_update() {
        let items = vec![Modifier::new("A", 1, true), Modifier::new("B", 2, false), Modifier::new("C", 3, true)];
        let mut panels = vec![Panel { idname: "STATIC".into(), instanced: false, custom_data: None }];
        assert_eq!(sync_panels("Owner", &mut panels, &items), SyncAction::Rebuild);
        assert_eq!(panels.len(), 3);
        assert_eq!(sync_panels("Owner2", &mut panels, &items), SyncAction::UpdatePointers);
        assert!(panels[1].custom_data.as_ref().unwrap().starts_with("Owner2:"));
    }
    #[test] fn shape_change_rebuilds() {
        let mut panels = Vec::new();
        sync_panels("O", &mut panels, &[Modifier::new("A", 1, true)]);
        assert_eq!(sync_panels("O", &mut panels, &[Modifier::new("A", 9, true)]), SyncAction::Rebuild);
    }
}
