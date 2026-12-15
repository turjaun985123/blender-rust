//! Preview region drawing decisions and geometry: special (hover)
//! preview state, render-size computation, reference-frame rectangles,
//! scope graticules and the ordered overlay draw plan.
//! Region-type values verified against DNA_space_enums.h.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_sequencer/sequencer_preview_draw.cc";
pub const ORIGINAL_LINES: u32 = 1932;
pub const STATUS: &str = "written-partial: GPU textures/shaders, scope compute shaders, text/mask/gpencil rendering and region draw callbacks omitted; state, geometry and draw-plan logic complete";

pub const SEQ_DRAW_IMG_IMBUF: i16 = 1;
pub const SEQ_DRAW_IMG_WAVEFORM: i16 = 2;
pub const SEQ_DRAW_IMG_VECTORSCOPE: i16 = 3;
pub const SEQ_DRAW_IMG_HISTOGRAM: i16 = 4;
pub const SEQ_DRAW_IMG_RGBPARADE: i16 = 5;
pub const SEQ_VIEW_SEQUENCE: i8 = 1;
pub const SEQ_VIEW_PREVIEW: i8 = 2;
pub const SEQ_VIEW_SEQUENCE_PREVIEW: i8 = 3;
pub const STRIP_TYPE_SOUND: i32 = 4;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RectF { pub xmin: f32, pub xmax: f32, pub ymin: f32, pub ymax: f32 }
impl RectF {
    pub fn size_x(&self) -> f32 { self.xmax - self.xmin }
    pub fn size_y(&self) -> f32 { self.ymax - self.ymin }
}

/// Hover-preview strip override (module-global upstream).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SpecialPreview { pub strip_id: Option<u64> }
impl SpecialPreview {
    pub fn set(&mut self, strip_id: Option<u64>) { self.strip_id = strip_id; }
    pub fn get(&self) -> Option<u64> { self.strip_id }
    pub fn clear(&mut self) { self.strip_id = None; }
    /// Hovering a non-sound strip selects it for preview.
    pub fn set_from_hover(&mut self, has_editing: bool, hovered: Option<(u64, i32)>) {
        if !has_editing { return; }
        if let Some((id, strip_type)) = hovered {
            if strip_type != STRIP_TYPE_SOUND { self.strip_id = Some(id); }
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderSizeMode { None, Scene, Proxy25, Proxy50, Proxy75, Proxy100 }
impl RenderSizeMode {
    pub fn scale_factor(&self, scene_size_percent: i32) -> f32 {
        match self {
            RenderSizeMode::None => 0.0,
            RenderSizeMode::Scene => scene_size_percent as f32 / 100.0,
            RenderSizeMode::Proxy25 => 0.25,
            RenderSizeMode::Proxy50 => 0.5,
            RenderSizeMode::Proxy75 => 0.75,
            RenderSizeMode::Proxy100 => 1.0,
        }
    }
}
/// sequencer_ibuf_get sizing: None mode yields no image at all.
pub fn ibuf_render_size(mode: RenderSizeMode, xsch: i32, ysch: i32, scene_size: i32) -> Option<(i32, i32)> {
    if mode == RenderSizeMode::None { return None; }
    let scale = mode.scale_factor(scene_size);
    Some(((scale * xsch as f32).round() as i32, (scale * ysch as f32).round() as i32))
}
pub fn sequencer_display_size(xsch: i32, ysch: i32, xasp: f32, yasp: f32) -> [f32; 2] {
    [xsch as f32 * (xasp / yasp), ysch as f32]
}
pub fn preview_get_full_position(view_tot: RectF) -> RectF { view_tot }
pub fn preview_get_full_texture_coord() -> RectF {
    RectF { xmin: 0.0, xmax: 1.0, ymin: 0.0, ymax: 1.0 }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlayFrameType { None, Rect, Reference }
pub fn preview_get_reference_position(
    overlay: OverlayFrameType, overlay_rect: RectF, view_tot: RectF,
) -> RectF {
    if overlay != OverlayFrameType::Rect { return view_tot; }
    RectF {
        xmin: view_tot.xmin + view_tot.size_x() * overlay_rect.xmin,
        xmax: view_tot.xmin + view_tot.size_x() * overlay_rect.xmax,
        ymin: view_tot.ymin + view_tot.size_y() * overlay_rect.ymin,
        ymax: view_tot.ymin + view_tot.size_y() * overlay_rect.ymax,
    }
}
pub fn preview_get_reference_texture_coord(overlay: OverlayFrameType, overlay_rect: RectF) -> RectF {
    if overlay == OverlayFrameType::Rect { overlay_rect } else { preview_get_full_texture_coord() }
}
/// Content/safety border rectangles inset by fractions of the frame.
pub fn borders_overlay_rects(view_tot: RectF, content: f32, safety: f32) -> (RectF, RectF) {
    let inset = |f: f32| RectF {
        xmin: view_tot.xmin + view_tot.size_x() * f,
        xmax: view_tot.xmax - view_tot.size_x() * f,
        ymin: view_tot.ymin + view_tot.size_y() * f,
        ymax: view_tot.ymax - view_tot.size_y() * f,
    };
    (inset(content), inset(safety))
}
pub fn get_scope_debug_name(region_type: i16) -> &'static str {
    match region_type {
        SEQ_DRAW_IMG_IMBUF => "imbuf",
        SEQ_DRAW_IMG_WAVEFORM => "waveform",
        SEQ_DRAW_IMG_VECTORSCOPE => "vectorscope",
        SEQ_DRAW_IMG_HISTOGRAM => "histogram",
        SEQ_DRAW_IMG_RGBPARADE => "rgb_parade",
        _ => "unknown",
    }
}
pub fn check_scope_needs_input_texture(region_type: i16) -> bool {
    region_type != SEQ_DRAW_IMG_IMBUF
}
/// Histogram bars: one quad per bin/channel scaled by the channel max.
pub fn histogram_bars(data: &[[u32; 3]], max_value: [u32; 3], area: RectF) -> Vec<(usize, RectF)> {
    let mut out = Vec::new();
    if data.is_empty() { return out; }
    let bin_w = area.size_x() / data.len() as f32;
    for (i, bin) in data.iter().enumerate() {
        for ch in 0..3 {
            if max_value[ch] == 0 || bin[ch] == 0 { continue; }
            let h = area.size_y() * bin[ch] as f32 / max_value[ch] as f32;
            out.push((ch, RectF {
                xmin: area.xmin + i as f32 * bin_w,
                xmax: area.xmin + (i + 1) as f32 * bin_w,
                ymin: area.ymin, ymax: area.ymin + h,
            }));
        }
    }
    out
}
/// Waveform graticule horizontal lines at 0/25/50/75/100 IRE-ish steps.
pub fn waveform_graticule(area: RectF) -> Vec<f32> {
    (0..=4).map(|i| area.ymin + area.size_y() * i as f32 / 4.0).collect()
}
pub fn rgb_to_cbcr(rgb: [f32; 3]) -> [f32; 2] {
    // BT.601 chroma, centred at 0.5.
    let cb = 0.5 - 0.168736 * rgb[0] - 0.331264 * rgb[1] + 0.5 * rgb[2];
    let cr = 0.5 + 0.5 * rgb[0] - 0.418688 * rgb[1] - 0.081312 * rgb[2];
    [cb, cr]
}
/// Vectorscope target points for the six colour bars.
pub fn vectorscope_targets(center: [f32; 2], radius: f32) -> Vec<[f32; 2]> {
    let bars = [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0],
                [0.0,1.0,1.0],[1.0,0.0,1.0],[1.0,1.0,0.0]];
    bars.iter().map(|rgb| {
        let [cb, cr] = rgb_to_cbcr(*rgb);
        [center[0] + (cb - 0.5) * 2.0 * radius, center[1] + (cr - 0.5) * 2.0 * radius]
    }).collect()
}
pub fn is_cursor_visible(view: i8, show_cursor: bool) -> bool {
    show_cursor && view != SEQ_VIEW_SEQUENCE
}
/// 2D cursor crosshair segments.
pub fn draw_cursor_2d_segments(cursor: [f32; 2], radius: f32) -> [([f32; 2], [f32; 2]); 4] {
    let [x, y] = cursor;
    [([x - radius, y], [x - radius * 0.4, y]),
     ([x + radius * 0.4, y], [x + radius, y]),
     ([x, y - radius], [x, y - radius * 0.4]),
     ([x, y + radius * 0.4], [x, y + radius])]
}
pub fn coords_region_view_align(view_min: [f32; 2], pixel_size: [f32; 2], coords: [f32; 2]) -> [f32; 2] {
    [view_min[0] + ((coords[0] - view_min[0]) / pixel_size[0]).round() * pixel_size[0],
     view_min[1] + ((coords[1] - view_min[1]) / pixel_size[1]).round() * pixel_size[1]]
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawStep {
    Clear, ColorRender, Scopes, Borders, MaskEdit, Gpencil,
    TextEdit, Cursor2d, RegisteredCallbacks, Empty,
}
/// Ordered preview draw plan for a region type / view combination.
pub fn preview_draw_plan(region_type: i16, has_ibuf: bool, show_overlays: bool) -> Vec<DrawStep> {
    if !has_ibuf { return vec![DrawStep::Clear, DrawStep::Empty]; }
    let mut plan = vec![DrawStep::Clear];
    if region_type == SEQ_DRAW_IMG_IMBUF {
        plan.push(DrawStep::ColorRender);
    } else {
        plan.push(DrawStep::Scopes);
    }
    if show_overlays && region_type == SEQ_DRAW_IMG_IMBUF {
        plan.extend([DrawStep::Borders, DrawStep::MaskEdit, DrawStep::Gpencil,
                     DrawStep::TextEdit, DrawStep::Cursor2d]);
    }
    plan.push(DrawStep::RegisteredCallbacks);
    plan
}
/// Scrubbing region only draws while scrubbing with a preview view.
pub fn scrubbing_region_should_draw(scrubbing: bool, view: i8) -> bool {
    scrubbing && view != SEQ_VIEW_SEQUENCE
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sizing_and_reference() {
        assert_eq!(ibuf_render_size(RenderSizeMode::None, 1920, 1080, 100), None);
        assert_eq!(ibuf_render_size(RenderSizeMode::Proxy50, 1920, 1080, 100), Some((960, 540)));
        let tot = RectF { xmin: 0.0, xmax: 100.0, ymin: 0.0, ymax: 50.0 };
        let r = preview_get_reference_position(
            OverlayFrameType::Rect,
            RectF { xmin: 0.25, xmax: 0.75, ymin: 0.0, ymax: 1.0 }, tot);
        assert_eq!((r.xmin, r.xmax), (25.0, 75.0));
    }
    #[test] fn plan_and_scopes() {
        assert_eq!(get_scope_debug_name(SEQ_DRAW_IMG_HISTOGRAM), "histogram");
        assert!(check_scope_needs_input_texture(SEQ_DRAW_IMG_WAVEFORM));
        assert_eq!(preview_draw_plan(SEQ_DRAW_IMG_IMBUF, false, true),
                   vec![DrawStep::Clear, DrawStep::Empty]);
        let bars = histogram_bars(&[[10, 0, 5]], [10, 1, 5],
            RectF { xmin: 0.0, xmax: 10.0, ymin: 0.0, ymax: 10.0 });
        assert_eq!(bars.len(), 2);
    }
}
