//! UIList example 3: timeline markers with jump-to-marker operator.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.UIList.3.py";
pub const ORIGINAL_LINES: u32 = 102;
pub const STATUS: &str = "written-partial: bpy UIList/Operator/Panel registration and region active-item lookup (marker logic written)";
#[derive(Clone, Debug, PartialEq)]
pub enum LayoutItem { Label(&'static str), Operator { idname: &'static str, action: Option<&'static str> },
    Box(Vec<LayoutItem>), Row(Vec<LayoutItem>), TemplateList { list_type: &'static str, list_id: &'static str,
    data_prop: &'static str, active_prop: &'static str, kind: Option<&'static str> }, Prop(&'static str) }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Context { pub has_object: bool }

pub const LISTTYPE_NAME: &str = "SCENE_UL_timeline_markers"; pub const LIST_ID: &str = "";
pub const OPERATOR_IDNAME: &str = "scene.timeline_marker_jump_example";
pub const OPERATOR_OPTIONS: &[&str] = &["REGISTER", "UNDO_GROUPED"];
pub const PANEL_IDNAME: &str = "SCENE_PT_timeline_markers_example";
#[derive(Clone, Debug, Default)] pub struct TimelineMarker { pub name: String, pub frame: i64,
    pub camera: Option<String> }
pub fn draw_item(marker: &TimelineMarker, frame_current: i64) -> (LayoutItem, &'static str, String) {
    let is_current = marker.frame == frame_current;
    (LayoutItem::Row(vec![LayoutItem::Prop("name")]),
     if is_current { "MARKER_HLT" } else { "MARKER" }, marker.frame.to_string()) }
/// Jump operator: out-of-range index cancels, otherwise sets the frame.
pub fn jump_execute(index: i64, markers: &[TimelineMarker], frame_current: &mut i64) -> &'static str {
    if index < 0 || index as usize >= markers.len() { return "CANCELLED"; }
    *frame_current = markers[index as usize].frame; "FINISHED" }
/// Panel draw: template list, then selected marker frame/camera + jump button.
/// Returns `None` past the early-return when the active index is out of range
/// (note: the original only checks `>= len`, a negative index would wrap).
pub fn panel_draw(markers: &[TimelineMarker], active_index: i64) -> Option<Vec<LayoutItem>> {
    let mut items = vec![LayoutItem::TemplateList { list_type: LISTTYPE_NAME, list_id: LIST_ID,
        data_prop: "timeline_markers", active_prop: "", kind: None }];
    if active_index >= markers.len() as i64 { return None; }
    items.extend([LayoutItem::Prop("frame"), LayoutItem::Prop("camera"),
        LayoutItem::Operator { idname: OPERATOR_IDNAME, action: None }]);
    Some(items) }
pub const CLASSES: &[&str] = &["SCENE_UL_timeline_markers",
    "SCENE_OT_timeline_marker_jump_example", "SCENE_PT_timeline_markers_example"];
pub fn register() -> Vec<String> { CLASSES.iter().map(|c| format!("register_class({})", c)).collect() }
pub fn unregister() -> Vec<String> { CLASSES.iter().rev().map(|c| format!("unregister_class({})", c)).collect() }
#[cfg(test)] mod tests { use super::*;
    #[test] fn jump() { let markers = vec![TimelineMarker { name: "A".into(), frame: 24, camera: None }];
        let mut frame = 1; assert_eq!(jump_execute(0, &markers, &mut frame), "FINISHED");
        assert_eq!(frame, 24); assert_eq!(jump_execute(-1, &markers, &mut frame), "CANCELLED");
        assert_eq!(draw_item(&markers[0], 24).1, "MARKER_HLT"); } }
