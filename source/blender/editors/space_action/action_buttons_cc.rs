//! Action editor buttons region: upstream registration body is disabled
//! (`#if 0`); the two planned panel types are kept as layout data.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_action/action_buttons.cc";
pub const ORIGINAL_LINES: u32 = 55;
pub const STATUS: &str = "written";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PanelTypeDef { pub idname: &'static str, pub label: &'static str,
    pub draw: &'static str, pub poll: &'static str, pub enabled: bool }
/// Panels inside the disabled upstream block; not registered.
pub const PLANNED_PANELS: &[PanelTypeDef] = &[
    PanelTypeDef { idname: "ACTION_PT_properties", label: "Active F-Curve",
        draw: "action_anim_panel_properties", poll: "action_anim_panel_poll", enabled: false },
    PanelTypeDef { idname: "ACTION_PT_key_properties", label: "Active Keyframe",
        draw: "action_anim_panel_key_properties", poll: "action_anim_panel_poll", enabled: false },
    PanelTypeDef { idname: "ACTION_PT_modifiers", label: "Modifiers",
        draw: "action_anim_panel_modifiers", poll: "action_anim_panel_poll", enabled: false },
];
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RegionType { pub paneltypes: Vec<PanelTypeDef> }
/// Registers nothing, matching the disabled upstream body.
pub fn action_buttons_register(_region_type: &mut RegionType) {}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn registers_nothing() {
        let mut rt = RegionType::default();
        action_buttons_register(&mut rt);
        assert!(rt.paneltypes.is_empty());
        assert_eq!(PLANNED_PANELS.len(), 3);
        assert!(PLANNED_PANELS.iter().all(|p| !p.enabled));
    }
}
