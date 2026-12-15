//! Sequencer side panels: grease pencil and metadata.
//! Self-contained Rust equivalent over local stand-in types; no upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_sequencer/sequencer_buttons.cc";
pub const ORIGINAL_LINES: u32 = 107;
pub const STATUS: &str = "written-partial: panel drawing omitted";

/// Panel type definition stand-in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PanelDef { pub idname: &'static str, pub label: &'static str, pub category: &'static str }
pub const PANELS: &[PanelDef] = &[
    PanelDef{idname:"SEQUENCER_PT_gpencil",label:"Grease Pencil",category:"Strip"},
    PanelDef{idname:"SEQUENCER_PT_metadata",label:"Metadata",category:"Strip"},
];
pub const REGISTER_FUNCTION: &str = "sequencer_buttons_register";
/// Grease-pencil panel shows for grease-pencil strips.
pub fn grease_pencil_panel_poll(active_strip_is_gpencil: bool) -> bool { active_strip_is_gpencil }
/// Metadata panel shows when the active strip carries metadata.
pub fn metadata_panel_context_poll(has_active_strip: bool, has_metadata: bool) -> bool {
    has_active_strip && has_metadata
}
/// Panels whose poll passes, in registration order.
pub fn visible_panels(active_strip_is_gpencil: bool, has_active_strip: bool, has_metadata: bool)
    -> Vec<&'static str> {
    let mut out = Vec::new();
    if grease_pencil_panel_poll(active_strip_is_gpencil) { out.push(PANELS[0].idname); }
    if metadata_panel_context_poll(has_active_strip, has_metadata) { out.push(PANELS[1].idname); }
    out
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn panel_polls(){
   assert_eq!(visible_panels(true,true,true).len(),2);
   assert!(visible_panels(false,false,false).is_empty());
 }
}
