//! Brush asset activation toggle behaviour and save-as local copy.
pub const ORIGINAL_PATH: &str = "tests/python/sculpt_paint/brush_asset_test.py";
pub const ORIGINAL_LINES: u32 = 72;
pub const STATUS: &str = "written-partial: essential brush assets replaced by stand-in brush registry";
use std::collections::BTreeMap;
pub const ESSENTIALS: &str = "ESSENTIALS";
pub fn relative_asset_identifier(brush: &str) -> String {
    format!("brushes/essentials_brushes-mesh_sculpt.blend/Brush/{brush}")
}
#[derive(Clone, Debug, PartialEq)]
pub struct Brush { pub name: String, pub sculpt_brush_type: String,
    pub users: usize }
#[derive(Clone, Debug)]
pub struct ToolSettings { pub mode: String, pub brush: String,
    pub previous_brush: Option<String>, pub brushes: BTreeMap<String, Brush> }
impl ToolSettings {
    pub fn new() -> Self {
        let mut brushes = BTreeMap::new();
        for (name, ty) in [("Draw", "DRAW"), ("Smooth", "SMOOTH"),
                           ("Mask", "MASK")] {
            brushes.insert(name.to_string(), Brush { name: name.into(),
                sculpt_brush_type: ty.into(), users: 1 });
        }
        Self { mode: "OBJECT".into(), brush: "Draw".into(),
               previous_brush: None, brushes }
    }
    /// brush.asset_activate; with use_toggle, activating the already
    /// active brush switches back to the previously activated one.
    pub fn asset_activate(&mut self, brush: &str, use_toggle: bool)
        -> &'static str {
        if use_toggle && self.brush == brush {
            if let Some(previous) = self.previous_brush.take() {
                self.previous_brush = Some(self.brush.clone());
                self.brush = previous;
                return "FINISHED";
            }
        }
        if self.brush != brush {
            self.previous_brush = Some(self.brush.clone());
            self.brush = brush.to_string();
        }
        "FINISHED"
    }
    pub fn asset_save_as(&mut self, name: &str, library: &str,
                         _catalog_path: &str) -> &'static str {
        assert_eq!(library, "LOCAL");
        let source = self.brushes[&self.brush].clone();
        self.brushes.insert(name.to_string(), Brush {
            name: name.into(), sculpt_brush_type: source.sculpt_brush_type,
            users: 1 });
        "FINISHED"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn activate_set_up() -> ToolSettings {
        let mut ts = ToolSettings::new();
        ts.mode = "SCULPT".into();
        ts.asset_activate("Draw", false);
        ts
    }
    #[test] fn test_loads_essential_asset() {
        let mut ts = activate_set_up();
        assert_eq!(relative_asset_identifier("Smooth"),
            "brushes/essentials_brushes-mesh_sculpt.blend/Brush/Smooth");
        let result = ts.asset_activate("Smooth", false);
        assert_eq!(result, "FINISHED");
        assert_eq!(ts.brush, "Smooth");
    }
    #[test] fn test_toggle_when_brush_differs_sets_specified_brush() {
        let mut ts = activate_set_up();
        ts.asset_activate("Mask", true);
        assert_eq!(ts.brush, "Mask");
    }
    #[test] fn test_toggle_when_brush_matches_sets_previous_brush() {
        let mut ts = activate_set_up();
        ts.asset_activate("Mask", true);
        assert_eq!(ts.brush, "Mask");
        ts.asset_activate("Mask", true);
        assert_eq!(ts.brush, "Draw");
    }
    #[test] fn test_saves_asset_locally() {
        let mut ts = ToolSettings::new();
        ts.mode = "SCULPT".into();
        ts.asset_activate("Smooth", false);
        let result = ts.asset_save_as("Local Copy", "LOCAL", "");
        assert_eq!(result, "FINISHED");
        assert!(ts.brushes.contains_key("Local Copy"));
        let local = &ts.brushes["Local Copy"];
        assert_eq!(local.sculpt_brush_type, "SMOOTH");
        assert!(local.users >= 1);
    }
}
