//! Render view show/cancel: area selection decision logic.
//!
//! Original: `source/blender/editors/render/render_view.cc` (418 lines, upstream commit 7d892b4e).
//! Self-contained Rust re-implementation over stand-in types; no upstream
//! code copied. Host integration (DNA/RNA/window-manager/GPU) is modelled
//! by the plain data types below so the logic is testable in isolation.

pub const ORIGINAL_PATH: &str = "source/blender/editors/render/render_view.cc";
pub const ORIGINAL_LINES: u32 = 418;
pub const STATUS: &str = "written-partial: window/area/space mutation omitted; area-selection and toggle/cancel decision logic over stand-ins";

/// Static operator definition mirroring the upstream `wmOperatorType` setup:
/// identity, callbacks (by name, resolved by the host), flags and RNA props.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub idname: &'static str, pub name: &'static str, pub description: &'static str,
    pub exec: Option<&'static str>, pub poll: Option<&'static str>,
    pub invoke: Option<&'static str>, pub modal: Option<&'static str>,
    pub cancel: Option<&'static str>, pub ui: Option<&'static str>,
    pub flags: &'static [&'static str],
    pub properties: &'static [(&'static str, &'static str)],
}
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "RENDER_OT_view_cancel", name: "Cancel Render View",
        description: "Cancel showing the render view", exec: Some("render_view_cancel_exec"), poll: Some("ED_operator_image_active"),
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &[], properties: &[] },
    OperatorDef { idname: "RENDER_OT_view_show", name: "Show/Hide Render View",
        description: "Toggle show render view", exec: None, poll: Some("ED_operator_screenactive"),
        invoke: Some("render_view_show_invoke"), modal: None, cancel: None, ui: None,
        flags: &[], properties: &[] },
];
pub fn operator_by_idname(idname: &str) -> Option<&'static OperatorDef> {
    OPERATORS.iter().find(|op| op.idname == idname)
}
pub fn operator_ids() -> Vec<&'static str> { OPERATORS.iter().map(|op| op.idname).collect() }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Area { pub id: u32, pub space_type: String, pub width: u32, pub height: u32,
    pub shows_render_result: bool, pub image_empty: bool }
impl Area {
    pub fn area_px(&self) -> u64 { self.width as u64 * self.height as u64 }
    pub fn is_image_editor(&self) -> bool { self.space_type == "IMAGE_EDITOR" }
}
pub fn biggest_non_image_area(areas: &[Area]) -> Option<&Area> {
    areas.iter().filter(|a| !a.is_image_editor()).max_by_key(|a| a.area_px())
}
pub fn find_area_showing_render_result(areas: &[Area]) -> Option<&Area> {
    areas.iter().find(|a| a.is_image_editor() && a.shows_render_result)
}
pub fn find_area_image_empty(areas: &[Area]) -> Option<&Area> {
    areas.iter().find(|a| a.is_image_editor() && a.image_empty)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderViewAction { ShowExisting(u32), ReuseEmpty(u32), ConvertArea(u32), NoArea }
/// Open order: area already showing result, else empty image editor, else
/// convert the biggest non-image area.
pub fn render_view_open(areas: &[Area]) -> RenderViewAction {
    if let Some(a) = find_area_showing_render_result(areas) { return RenderViewAction::ShowExisting(a.id); }
    if let Some(a) = find_area_image_empty(areas) { return RenderViewAction::ReuseEmpty(a.id); }
    if let Some(a) = biggest_non_image_area(areas) { return RenderViewAction::ConvertArea(a.id); }
    RenderViewAction::NoArea
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToggleResult { Shown(u32), Hidden(u32), Nothing }
pub fn view_show_toggle(areas: &[Area], render_result_visible: bool) -> ToggleResult {
    if render_result_visible {
        return match find_area_showing_render_result(areas) {
            Some(a) => ToggleResult::Hidden(a.id), None => ToggleResult::Nothing };
    }
    match render_view_open(areas) {
        RenderViewAction::ShowExisting(id)|RenderViewAction::ReuseEmpty(id)
        |RenderViewAction::ConvertArea(id) => ToggleResult::Shown(id),
        RenderViewAction::NoArea => ToggleResult::Nothing,
    }
}
pub fn view_cancel(areas: &[Area], image_editor_active: bool) -> Option<u32> {
    if !image_editor_active { return None; }
    find_area_showing_render_result(areas).map(|a| a.id)
}
pub fn poll_view_show(screen_active: bool) -> bool { screen_active }
pub fn poll_view_cancel(image_active: bool) -> bool { image_active }
#[cfg(test)]
mod tests {
    use super::*;
    fn area(id: u32, space: &str, w: u32, h: u32) -> Area {
        Area{id,space_type:space.into(),width:w,height:h,shows_render_result:false,image_empty:false}
    }
    #[test] fn open_order() {
        let mut areas = vec![area(1,"VIEW_3D",800,600), area(2,"IMAGE_EDITOR",400,400)];
        assert_eq!(render_view_open(&areas), RenderViewAction::ConvertArea(1));
        areas[1].image_empty = true;
        assert_eq!(render_view_open(&areas), RenderViewAction::ReuseEmpty(2));
        areas[1].shows_render_result = true;
        assert_eq!(render_view_open(&areas), RenderViewAction::ShowExisting(2));
        assert_eq!(view_show_toggle(&areas, true), ToggleResult::Hidden(2));
        assert_eq!(view_cancel(&areas, true), Some(2));
        assert_eq!(render_view_open(&[]), RenderViewAction::NoArea);
        assert_eq!(OPERATORS.len(), 2);
    }
}
