//! Sequencer view operators: framing, zoom ratio, ghost border, sampling.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_sequencer/sequencer_view.cc";
pub const ORIGINAL_LINES: u32 = 603;
pub const STATUS: &str = "written-partial: context/region/View2D mutation and image sampling are stand-in value operations; operator definitions complete";
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum OperatorStatus { Finished, Cancelled }
#[derive(Debug, Clone, PartialEq)]
pub struct OperatorDef { pub name: &'static str, pub idname: &'static str, pub description: &'static str, pub flag: u32, pub poll: &'static str, pub properties: &'static [&'static str] }
pub const OPTYPE_REGISTER: u32 = 1 << 0; pub const OPTYPE_UNDO: u32 = 1 << 1; pub const OPTYPE_BLOCKING: u32 = 1 << 2;
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { name: "Sample Color", idname: "SEQUENCER_OT_sample", description: "Use mouse to sample color in current frame", flag: OPTYPE_BLOCKING, poll: "ED_imbuf_sample_poll", properties: &["size:int=1 range=1..128 soft=1..64 subtype=PIXEL hidden skip_save"] },
    OperatorDef { name: "Frame All", idname: "SEQUENCER_OT_view_all", description: "View all the strips in the sequencer", flag: OPTYPE_REGISTER, poll: "ED_operator_sequencer_active", properties: &[] },
    OperatorDef { name: "Go to Current Frame", idname: "SEQUENCER_OT_view_frame", description: "Move the view to the current frame", flag: 0, poll: "ED_operator_sequencer_active", properties: &[] },
    OperatorDef { name: "Frame All", idname: "SEQUENCER_OT_view_all_preview", description: "Zoom preview to fit in the area", flag: OPTYPE_REGISTER, poll: "ED_operator_sequencer_active", properties: &[] },
    OperatorDef { name: "Sequencer View Zoom Ratio", idname: "SEQUENCER_OT_view_zoom_ratio", description: "Change zoom ratio of sequencer preview", flag: 0, poll: "ED_operator_sequencer_active", properties: &["ratio:float=1.0 step=1"] },
    OperatorDef { name: "Frame Selected", idname: "SEQUENCER_OT_view_selected", description: "Zoom the sequencer on the selected strips", flag: OPTYPE_REGISTER, poll: "sequencer_editing_initialized_and_active", properties: &[] },
    OperatorDef { name: "Border Offset View", idname: "SEQUENCER_OT_view_ghost_border", description: "Set the boundaries of the border used for offset view", flag: 0, poll: "sequencer_view_has_preview_poll", properties: &["gesture_box"] },
];
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RectF { pub xmin: f32, pub xmax: f32, pub ymin: f32, pub ymax: f32 }
impl RectF {
    pub fn size_x(&self) -> f32 { self.xmax - self.xmin } pub fn size_y(&self) -> f32 { self.ymax - self.ymin }
    pub fn union(&self, o: &RectF) -> RectF { RectF { xmin: self.xmin.min(o.xmin), xmax: self.xmax.max(o.xmax), ymin: self.ymin.min(o.ymin), ymax: self.ymax.max(o.ymax) } }
    pub fn resized(&self, w: f32, h: f32) -> RectF { let cx=(self.xmin+self.xmax)/2.0; let cy=(self.ymin+self.ymax)/2.0; RectF{xmin:cx-w/2.0,xmax:cx+w/2.0,ymin:cy-h/2.0,ymax:cy+h/2.0} }
}
pub const UI_TIME_SCRUB_MARGIN_Y: f32 = 16.0; pub const UI_TIME_CACHE_MARGIN_Y: f32 = 8.0;
pub const UI_MARKER_MARGIN_Y: f32 = 20.0; pub const V2D_SCROLL_HANDLE_HEIGHT: f32 = 12.0;
#[derive(Debug, Clone, Copy, Default)]
pub struct SpaceSeqView { pub show_overlay: bool, pub cache_show: bool, pub cache_final_out: bool, pub has_markers: bool, pub view_is_preview: bool, pub zoom_to_fit: bool }
pub fn seq_get_timeline_region_padding(s: &SpaceSeqView) -> (f32, f32) {
    let mut top = UI_TIME_SCRUB_MARGIN_Y;
    if s.show_overlay && s.cache_show && s.cache_final_out { top += UI_TIME_CACHE_MARGIN_Y; }
    let bottom = if !s.has_markers { V2D_SCROLL_HANDLE_HEIGHT } else { UI_MARKER_MARGIN_Y };
    (top, bottom)
}
pub fn seq_add_timeline_region_padding(s: &SpaceSeqView, view_box: &mut RectF, region_height: f32) {
    let (pad_top, pad_bottom) = seq_get_timeline_region_padding(s);
    if region_height <= 0.0 { return; }
    let h = view_box.size_y(); let scale = region_height / (region_height - pad_top - pad_bottom).max(1.0);
    let cy = (view_box.ymin + view_box.ymax) / 2.0; let nh = h * scale;
    view_box.ymin = cy - nh / 2.0; view_box.ymax = cy + nh / 2.0;
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StripBounds { pub left: f32, pub right: f32, pub channel: i32, pub selected: bool }
pub fn seq_view_collection_rect_timeline(strips: &[StripBounds]) -> Option<RectF> {
    let mut it = strips.iter(); let first = it.next()?;
    let mut r = RectF { xmin: first.left, xmax: first.right, ymin: first.channel as f32, ymax: first.channel as f32 + 1.0 };
    for s in it { r = r.union(&RectF { xmin: s.left, xmax: s.right, ymin: s.channel as f32, ymax: s.channel as f32 + 1.0 }); }
    Some(r)
}
pub fn seq_view_collection_rect_preview(boxes: &[RectF]) -> Option<RectF> {
    boxes.iter().copied().reduce(|a, b| a.union(&b))
}
pub fn sequencer_view_all_exec(strips: &[StripBounds]) -> Option<RectF> { seq_view_collection_rect_timeline(strips) }
pub fn sequencer_view_selected_exec(strips: &[StripBounds]) -> Option<RectF> {
    let sel: Vec<StripBounds> = strips.iter().copied().filter(|s| s.selected).collect();
    seq_view_collection_rect_timeline(&sel)
}
pub fn sequencer_view_frame_exec(cur: RectF, current_frame: f32) -> RectF {
    let w = cur.size_x(); RectF { xmin: current_frame - w / 2.0, xmax: current_frame + w / 2.0, ..cur }
}
pub fn seq_view_frame_fit(rect: RectF, region_w: f32, region_h: f32, image_w: f32, image_h: f32) -> RectF {
    if region_w <= 0.0 || region_h <= 0.0 || image_w <= 0.0 || image_h <= 0.0 { return rect; }
    let aspect = image_w / image_h; let region_aspect = region_w / region_h;
    if region_aspect > aspect { rect.resized(rect.size_y() * region_aspect, rect.size_y()) }
    else { rect.resized(rect.size_x(), rect.size_x() / region_aspect) }
}
pub fn view_frame_preview_scope(image_w: f32, image_h: f32, use_scene_size: bool, scene_w: f32, scene_h: f32) -> RectF {
    let (w, h) = if use_scene_size { (scene_w, scene_h) } else { (image_w, image_h) };
    RectF { xmin: 0.0, xmax: w, ymin: 0.0, ymax: h }
}
pub fn sequencer_view_all_preview_exec(image_w: f32, image_h: f32) -> RectF { view_frame_preview_scope(image_w, image_h, false, 0.0, 0.0) }
pub fn sequencer_view_zoom_ratio_exec(cur: RectF, mask_w: i32, mask_h: i32, render_w: i32, render_h: i32, ratio: f32) -> RectF {
    if render_w == 0 || render_h == 0 || ratio == 0.0 { return cur; }
    let facx = (mask_w + 1) as f32 / render_w as f32; let facy = (mask_h + 1) as f32 / render_h as f32;
    cur.resized((render_w as f32 * facx / ratio + 0.5).ceil(), (render_h as f32 * facy / ratio + 0.5).ceil())
}
pub fn view_ghost_border_exec(mut rect: RectF, tot: RectF) -> RectF {
    rect.xmin /= tot.size_x().abs(); rect.ymin /= tot.size_y().abs();
    rect.xmax /= tot.size_x().abs(); rect.ymax /= tot.size_y().abs();
    rect.xmin = (rect.xmin + 0.5).clamp(0.0, 1.0); rect.xmax = (rect.xmax + 0.5).clamp(0.0, 1.0);
    rect.ymin = (rect.ymin + 0.5).clamp(0.0, 1.0); rect.ymax = (rect.ymax + 0.5).clamp(0.0, 1.0); rect
}
#[cfg(test)]
mod tests { use super::*; #[test] fn framing() {
    let strips = [StripBounds{left:0.0,right:50.0,channel:1,selected:true}, StripBounds{left:10.0,right:90.0,channel:3,selected:false}];
    assert_eq!(sequencer_view_all_exec(&strips).unwrap().xmax, 90.0);
    assert_eq!(sequencer_view_selected_exec(&strips).unwrap().xmax, 50.0);
    assert_eq!(OPERATORS.len(), 7);
    let g = view_ghost_border_exec(RectF{xmin:-50.0,xmax:50.0,ymin:-25.0,ymax:25.0}, RectF{xmin:-100.0,xmax:100.0,ymin:-50.0,ymax:50.0});
    assert_eq!((g.xmin,g.xmax),(0.25,0.75));
} }
