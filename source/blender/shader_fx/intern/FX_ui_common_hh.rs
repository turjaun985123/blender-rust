//! Rust port of upstream Blender file `source/blender/shader_fx/intern/FX_ui_common.hh` (commit 7d892b4e).
//! GPL-2.0-or-later. Logic reimplemented; OS/library calls are recorded
//! as action values for the host layer to execute.

pub const ORIGINAL_PATH: &str = "source/blender/shader_fx/intern/FX_ui_common.hh";
pub const ORIGINAL_LINES: u32 = 55;
pub const STATUS: &str = "written-partial: Panel/PointerRNA/ARegionType host types recorded as opaque ids and draw-callback names";


/// PanelDrawFn: `void (*)(const bContext *, Panel *)`, named for the host.
pub type PanelDrawFn = &'static str;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// shaderfx_panel_end: draw error row if fx->error is set.
    PanelEnd { error: Option<String> },
    /// shaderfx_panel_get_property_pointers (+ optional object pointer).
    GetPropertyPointers { want_object_ptr: bool },
    /// shaderfx_panel_register(region_type, type, draw).
    PanelRegister { fx_type: &'static str, draw: PanelDrawFn },
    /// shaderfx_subpanel_register(region_type, name, label, header, draw, parent).
    SubpanelRegister { name: &'static str, label: &'static str,
                       draw_header: Option<PanelDrawFn>, draw: PanelDrawFn,
                       parent_idname: String },
}

pub fn panel_end_action(error: Option<&str>) -> Option<Action> {
    error.map(|e| Action::PanelEnd { error: Some(e.to_string()) })
}
/// Subpanel idname appends `name` to the parent idname with '_'.
pub fn subpanel_idname(parent_idname: &str, name: &str) -> String {
    format!("{parent_idname}_{name}")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn helpers() {
        assert_eq!(subpanel_idname("GPENCIL_PT_x", "blur"), "GPENCIL_PT_x_blur");
        assert_eq!(panel_end_action(None), None);
    }
}
