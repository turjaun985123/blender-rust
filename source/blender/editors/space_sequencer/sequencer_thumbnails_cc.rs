//! Timeline strip thumbnails: placement, cropping and draw batching.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_sequencer/sequencer_thumbnails.cc";
pub const ORIGINAL_LINES: u32 = 593;
pub const STATUS: &str = "written-partial: thumbnail cache/image buffers and GPU texture batch are stand-in ids/records; placement and cropping logic complete";
pub const THUMB_SIZE: i32 = 256;
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum StripType { Image, Movie, MovieClip, Scene, Sound, Color, Text, Meta, Other }
#[derive(Debug, Clone, PartialEq)]
pub struct StripThumbSource { pub strip_type: StripType, pub orig_width: i32, pub orig_height: i32, pub clip_size: Option<(i32,i32)>, pub scene_size: Option<(i32,i32)>, pub muted: bool, pub can_have_thumbnail: bool }
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StripDrawGeom { pub left_handle: f32, pub right_handle: f32, pub content_start: f32, pub content_end: f32, pub bottom: f32, pub top: f32, pub strip_content_top: f32, pub is_single_image: bool, pub start: f32 }
#[derive(Debug, Clone, Copy, PartialEq)] pub struct ViewRange { pub xmin: f32, pub xmax: f32 }
#[derive(Debug, Clone, PartialEq)]
pub struct SeqThumbInfo { pub image_id: Option<u64>, pub image_width: i32, pub left_handle: f32, pub right_handle: f32, pub bottom: f32, pub top: f32, pub x1: f32, pub x2: f32, pub y1: f32, pub y2: f32, pub cropx_min: f32, pub cropx_max: f32, pub is_muted: bool, pub frame: f32 }
pub fn image_size_to_thumb_size(w: &mut i32, h: &mut i32) {
    if *w <= 0 || *h <= 0 { *w = THUMB_SIZE; *h = THUMB_SIZE; return; }
    let scale = THUMB_SIZE as f32 / (*w).max(*h) as f32;
    if scale < 1.0 { *w = (*w as f32 * scale).round().max(1.0) as i32; *h = (*h as f32 * scale).round().max(1.0) as i32; }
}
pub fn strip_get_thumb_image_dimensions(strip: &StripThumbSource, pixelx: f32, pixely: f32, thumb_height: f32) -> (f32, f32, f32) {
    let (mut iw, mut ih) = (THUMB_SIZE, THUMB_SIZE);
    match strip.strip_type {
        StripType::Image | StripType::Movie => { iw = strip.orig_width; ih = strip.orig_height; }
        StripType::MovieClip => if let Some(s) = strip.clip_size { iw = s.0; ih = s.1; },
        StripType::Scene => if let Some(s) = strip.scene_size { iw = s.0; ih = s.1; },
        _ => {}
    }
    image_size_to_thumb_size(&mut iw, &mut ih);
    let aspect = iw as f32 / ih.max(1) as f32;
    let thumb_width = aspect * (thumb_height / pixely) * pixelx;
    (thumb_width, iw as f32, ih as f32)
}
pub fn is_thumbnail_in_view(frame: f32, thumb_width: f32, view: ViewRange) -> bool { frame < view.xmax && frame + thumb_width > view.xmin }
#[allow(clippy::too_many_arguments)]
pub fn add_thumbnail_at_frame(timeline_frame: f32, view: ViewRange, geom: &StripDrawGeom, thumb_width: f32, crop_left: f32, crop_right: f32, crop_x_multiplier: f32, upper_thumb_bound: f32, display_offset: f32, is_muted: bool, image: Option<(u64,i32)>, out: &mut Vec<SeqThumbInfo>) -> bool {
    let display_frame = timeline_frame + display_offset;
    let mut thumb_x_end = display_frame + thumb_width; let mut clipped = false;
    if display_frame > view.xmax { return false; }
    if thumb_x_end > upper_thumb_bound { thumb_x_end = upper_thumb_bound; clipped = true; }
    let crop_left = crop_left.max(0.0); let crop_right = crop_right.max(0.0);
    if crop_left > 0.0 || crop_right > 0.0 { clipped = true; }
    let cropx_min = crop_left * crop_x_multiplier;
    let cropx_max = (thumb_width - crop_right).min(thumb_x_end - display_frame) * crop_x_multiplier;
    if cropx_max - cropx_min < 1.0 { return false; }
    let Some((image_id, image_width)) = image else { return true; };
    let (mut cmin, mut cmax) = (0.0, (image_width - 1) as f32);
    if clipped { cmin = cropx_min.clamp(0.0, cmax); cmax = cropx_max.clamp(0.0, (image_width - 1) as f32); }
    out.push(SeqThumbInfo { image_id: Some(image_id), image_width, left_handle: geom.left_handle, right_handle: geom.right_handle,
        bottom: geom.bottom, top: geom.top, x1: display_frame + crop_left,
        x2: thumb_x_end.min(display_frame + thumb_width - crop_right), y1: geom.bottom, y2: geom.strip_content_top,
        cropx_min: cmin, cropx_max: cmax, is_muted, frame: timeline_frame });
    true
}
fn left_right(geom: &StripDrawGeom) -> (f32, f32, f32) {
    let left = geom.content_start.max(geom.left_handle);
    let right = if geom.is_single_image { left } else { geom.content_end.min(geom.right_handle) };
    let width = if geom.is_single_image { geom.right_handle - geom.left_handle } else { right - left };
    (left, right, width)
}
pub fn get_seq_strip_middle_thumbnail(view: ViewRange, geom: &StripDrawGeom, thumb_width: f32, upper: f32, muted: bool, image: Option<(u64,i32)>, out: &mut Vec<SeqThumbInfo>) {
    let (left, right, width) = left_right(geom);
    let middle = ((left + right) / 2.0).round();
    let offset = (if geom.is_single_image { width / 2.0 } else { 0.0 }) - thumb_width / 2.0;
    let crop = ((thumb_width - width).max(0.0)) / 2.0;
    if is_thumbnail_in_view(middle + offset, thumb_width, view) {
        add_thumbnail_at_frame(middle, view, geom, thumb_width, crop, crop, 1.0, upper, offset, muted, image, out);
    }
}
pub fn get_seq_strip_ends_thumbnails(view: ViewRange, geom: &StripDrawGeom, thumb_width: f32, upper: f32, only_right_selected: bool, muted: bool, image: Option<(u64,i32)>, out: &mut Vec<SeqThumbInfo>) {
    let (left, right, width) = left_right(geom);
    let overlap = (2.0 * thumb_width - width).max(0.0);
    let offset = (if geom.is_single_image { width } else { 0.0 }) - thumb_width;
    let (mut lcrop, mut rcrop) = (0.0, 0.0);
    if overlap > 0.0 && only_right_selected { lcrop = overlap; } else if overlap > 0.0 { rcrop = overlap; }
    if is_thumbnail_in_view(left, thumb_width, view) {
        add_thumbnail_at_frame(left, view, geom, thumb_width, 0.0, lcrop, 1.0, upper, 0.0, muted, image, out);
    }
    if is_thumbnail_in_view(right + offset, thumb_width, view) {
        add_thumbnail_at_frame(right, view, geom, thumb_width, rcrop, 0.0, 1.0, upper, offset, muted, image, out);
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum ThumbMode { All, MiddleOnly, EndsOnly }
#[allow(clippy::too_many_arguments)]
pub fn get_seq_strip_thumbnails(view: ViewRange, geom: &StripDrawGeom, strip: &StripThumbSource, pixelx: f32, pixely: f32, ui_scale: f32, mode: ThumbMode, only_right_selected: bool, image: Option<(u64,i32)>, out: &mut Vec<SeqThumbInfo>) {
    if !strip.can_have_thumbnail { return; }
    let thumb_height = geom.strip_content_top - geom.bottom;
    if thumb_height / pixely <= 20.0 * ui_scale { return; }
    let (thumb_width, _iw, ih) = strip_get_thumb_image_dimensions(strip, pixelx, pixely, thumb_height);
    if thumb_width <= 0.0 { return; }
    let crop_mult = 1.0 / pixelx / (thumb_height / ih / pixely);
    let _ = crop_mult;
    let upper = if geom.is_single_image { geom.right_handle } else { geom.right_handle.min(geom.content_end) };
    match mode {
        ThumbMode::MiddleOnly => { get_seq_strip_middle_thumbnail(view, geom, thumb_width, upper, strip.muted, image, out); return; }
        ThumbMode::EndsOnly => { get_seq_strip_ends_thumbnails(view, geom, thumb_width, upper, only_right_selected, strip.muted, image, out); return; }
        ThumbMode::All => {}
    }
    let first = geom.left_handle.max(geom.start).max(view.xmin);
    let mut frame = first;
    // Step by thumbnail width from the first drawable frame, clipped at upper bound.
    let mut guard = 0;
    while frame < upper && frame < view.xmax && guard < 10000 {
        if !add_thumbnail_at_frame(frame, view, geom, thumb_width, 0.0, 0.0, crop_mult, upper, 0.0, strip.muted, image, out) { break; }
        frame += thumb_width; guard += 1;
    }
}
#[derive(Debug, Default, Clone, PartialEq)]
pub struct ThumbsDrawBatch { pub thumbs: Vec<SeqThumbInfo>, pub flushed: Vec<usize> }
impl ThumbsDrawBatch {
    pub fn add(&mut self, t: SeqThumbInfo) { self.thumbs.push(t); }
    pub fn flush(&mut self) { if !self.thumbs.is_empty() { self.flushed.push(self.thumbs.len()); self.thumbs.clear(); } }
}
pub fn draw_strip_thumbnails(thumbs: Vec<SeqThumbInfo>) -> ThumbsDrawBatch {
    let mut b = ThumbsDrawBatch::default(); for t in thumbs { b.add(t); } b.flush(); b
}
#[cfg(test)]
mod tests { use super::*; #[test] fn placement() {
    let geom = StripDrawGeom{left_handle:0.0,right_handle:100.0,content_start:0.0,content_end:100.0,bottom:1.0,top:2.0,strip_content_top:1.8,is_single_image:false,start:0.0};
    let strip = StripThumbSource{strip_type:StripType::Movie,orig_width:1920,orig_height:1080,clip_size:None,scene_size:None,muted:false,can_have_thumbnail:true};
    let mut out=Vec::new();
    get_seq_strip_thumbnails(ViewRange{xmin:0.0,xmax:100.0},&geom,&strip,0.1,0.01,1.0,ThumbMode::EndsOnly,false,Some((7,256)),&mut out);
    assert_eq!(out.len(),2); assert!(is_thumbnail_in_view(50.0,10.0,ViewRange{xmin:0.0,xmax:100.0}));
    let mut w=1920; let mut h=1080; image_size_to_thumb_size(&mut w,&mut h); assert_eq!(w,256);
} }
