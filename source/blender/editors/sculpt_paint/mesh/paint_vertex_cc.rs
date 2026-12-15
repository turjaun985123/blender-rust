//! Vertex paint: shared vwpaint stroke helpers (front-face, accumulate,
//! toggle settings, cache invariants/variants), color blending with
//! non-accumulate clipping and lock-alpha, draw/blur/smear/average brushes,
//! mode enter/exit/toggle and set-color operator. Stand-ins: Paint/Brush/
//! SculptSession -> settings structs; PBVH nodes -> vert slices; texture
//! sampling -> supplied rgba. Brush-type values verified in DNA enums.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/paint_vertex.cc";
pub const ORIGINAL_LINES: u32 = 2095;
pub const STATUS: &str = "written-partial: PBVH/texture/session stand-ins, blend/brush/operator logic faithful";
pub type Color4f = [f32; 4];
pub type Color4b = [u8; 4];
pub type Float3 = [f32; 3];
pub const BRUSH_FRONTFACE: u32 = 1 << 0;
pub const BRUSH_ACCUMULATE: u32 = 1 << 1;
pub const BRUSH_LOCK_ALPHA: u32 = 1 << 2;
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(i32)]
pub enum VertexBrushType { #[default] Draw = 0, Blur = 1, Average = 2, Smear = 3 }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(i32)]
pub enum WeightBrushType { #[default] Draw = 0, Blur = 1, Average = 2, Smear = 3 }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ObjectMode { VertexPaint, WeightPaint, Other }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum FalloffShape { #[default] Sphere, Tube }
pub fn is_zero_f(c: Color4f) -> bool { c == [0.0; 4] }
pub fn is_zero_b(c: Color4b) -> bool { c == [0; 4] }
/// Byte colors are sqrt-encoded upstream (color::decode/encode).
pub fn decode_byte(c: Color4b) -> Color4f {
    let d = |v: u8| { let x = v as f32 / 255.0; x * x };
    [d(c[0]), d(c[1]), d(c[2]), c[3] as f32 / 255.0]
}
pub fn encode_byte(c: Color4f) -> Color4b {
    let e = |v: f32| (v.clamp(0.0, 1.0).sqrt() * 255.0).round() as u8;
    [e(c[0]), e(c[1]), e(c[2]), (c[3].clamp(0.0, 1.0) * 255.0).round() as u8]
}
#[derive(Clone, Debug, Default)]
pub struct BrushSettings {
    pub flag: u32,
    pub vertex_brush_type: VertexBrushType,
    pub weight_brush_type: WeightBrushType,
    pub blend_mode: i32,
    pub falloff_shape: FalloffShape,
    pub has_texture: bool,
    pub alpha: f32,
    pub radius: f32,
    pub color: Float3,
    pub secondary_color: Float3,
}
pub fn test_brush_angle_falloff(brush: &BrushSettings, angle_cos: f32) -> bool {
    if brush.flag & BRUSH_FRONTFACE == 0 { return true; }
    angle_cos > 0.0
}
pub fn use_normal(brush: &BrushSettings) -> bool { brush.flag & BRUSH_FRONTFACE != 0 }
/// Smear always accumulates, in both vertex and weight paint.
pub fn brush_use_accumulate_ex(brush: &BrushSettings, mode: ObjectMode) -> bool {
    brush.flag & BRUSH_ACCUMULATE != 0
        || match mode {
            ObjectMode::VertexPaint => brush.vertex_brush_type == VertexBrushType::Smear,
            _ => brush.weight_brush_type == WeightBrushType::Smear,
        }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum StrokeMode { #[default] Normal, Invert }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum BrushSwitchMode { #[default] None, Smooth }
#[derive(Clone, Debug, Default)]
pub struct StrokeToggleSettings {
    pub invert: bool,
    pub alt_smooth: bool,
    pub original_active_brush: Option<String>,
    pub original_brush_size: i32,
}
pub fn create_toggle_settings(mode: StrokeMode, switch: BrushSwitchMode, pen_flip: bool)
    -> StrokeToggleSettings {
    StrokeToggleSettings {
        invert: mode == StrokeMode::Invert || pen_flip,
        alt_smooth: switch == BrushSwitchMode::Smooth,
        ..Default::default()
    }
}
/// Alt-smooth switches to the "Blur" essentials brush, keeping size.
pub fn smooth_brush_toggle_on(toggle: &mut StrokeToggleSettings, current_brush: &str,
                              current_size: i32, blur_brush_size: i32, blur_available: bool) -> bool {
    if !blur_available {
        toggle.original_active_brush = None;
        return false;
    }
    toggle.original_active_brush = Some(current_brush.to_string());
    toggle.original_brush_size = blur_brush_size;
    let _ = current_size; // applied to the blur brush upstream
    true
}
pub fn smooth_brush_toggle_off(toggle: &mut StrokeToggleSettings) -> Option<(String, i32)> {
    toggle.original_active_brush.take()
        .map(|name| (name, toggle.original_brush_size))
}
#[derive(Clone, Debug, Default)]
pub struct StrokeCache {
    pub base_brush_strength: f32,
    pub bstrength: f32,
    pub accum: bool,
    pub initial_hsv_jitter: Option<u32>,
    pub location: Float3,
    pub mouse: [f32; 2],
    pub pressure: f32,
    pub first_time: bool,
    pub initial_radius: f32,
    pub radius: f32,
    pub radius_squared: f32,
    pub sculpt_normal_symm: Float3,
    pub view_normal_symm: Float3,
}
pub fn update_cache_invariants(cache: &mut StrokeCache, brush_alpha: f32, color_jitter: bool,
                               jitter_seed: u32) {
    cache.base_brush_strength = brush_alpha;
    cache.bstrength = brush_alpha;
    cache.accum = true;
    if color_jitter { cache.initial_hsv_jitter = Some(jitter_seed); }
}
pub fn update_cache_variants(cache: &mut StrokeCache, location: Float3, mouse: [f32; 2],
                             pressure: f32, supports_dynamic_size: bool, first_step: bool,
                             object_space_radius: f32, use_size_pressure: bool,
                             size_curve: &dyn Fn(f32) -> f32) {
    cache.location = location;
    cache.mouse = mouse;
    if supports_dynamic_size || cache.first_time { cache.pressure = pressure; }
    if first_step { cache.initial_radius = object_space_radius; }
    cache.radius = if use_size_pressure && supports_dynamic_size {
        cache.initial_radius * size_curve(cache.pressure)
    } else { cache.initial_radius };
    cache.radius_squared = cache.radius * cache.radius;
}
pub fn update_sculpt_normal(cache: &mut StrokeCache, brush: &BrushSettings,
                            sampled_plane_normal: Option<Float3>) {
    if !use_normal(brush) {
        cache.sculpt_normal_symm = [0.0; 3];
        return;
    }
    cache.sculpt_normal_symm = match brush.falloff_shape {
        FalloffShape::Sphere => sampled_plane_normal.unwrap_or([0.0; 3]),
        FalloffShape::Tube => cache.view_normal_symm,
    };
}
pub fn get_brush_alpha_data(brush_radius: f32, brush_alpha: f32, pressure: f32,
                            use_size_pressure: bool, use_alpha_pressure: bool,
                            curve: &dyn Fn(f32) -> f32) -> (f32, f32, f32) {
    (brush_radius * if use_size_pressure { curve(pressure) } else { 1.0 },
     brush_alpha,
     if use_alpha_pressure { curve(pressure) } else { 1.0 })
}
#[derive(Clone, Copy, Debug, Default)]
pub struct PollContext {
    pub has_active_object: bool,
    pub is_mesh: bool,
    pub data_editable: bool,
    pub in_vertex_paint: bool,
    pub faces_num: usize,
    pub has_brush: bool,
    pub in_view3d: bool,
    pub in_window_region: bool,
    pub active_tool_is_brush: bool,
}
pub fn mode_toggle_poll_test(c: &PollContext) -> bool {
    c.has_active_object && c.is_mesh && c.data_editable
}
pub fn vertex_paint_mode_poll(c: &PollContext) -> bool {
    c.has_active_object && c.is_mesh && c.in_vertex_paint && c.faces_num > 0
}
pub fn vertex_paint_poll_ex(c: &PollContext, check_tool: bool) -> bool {
    vertex_paint_mode_poll(c) && c.has_brush && c.in_view3d && c.in_window_region
        && (!check_tool || c.active_tool_is_brush)
}
pub fn current_color(brush: &BrushSettings, secondary: bool) -> Color4f {
    let c = if secondary { brush.secondary_color } else { brush.color };
    [c[0], c[1], c[2], 1.0] // alpha unused upstream
}
/// Scalar blend modes (IMB values); color modes beyond these use mix.
pub fn mix_channel(mode: i32, curr: f32, paint: f32, alpha: f32) -> f32 {
    let blended = match mode {
        1 => curr + paint,                       // add
        2 => curr - paint,                       // sub
        3 => curr * paint,                       // mul
        4 => curr.max(paint),                    // lighten
        5 => curr.min(paint),                    // darken
        6 => curr,                               // erase alpha (rgb kept)
        7 => curr,                               // add alpha
        _ => paint,
    };
    curr + (blended - curr) * alpha.clamp(0.0, 1.0)
}
pub fn mix_colors(mode: i32, curr: Color4f, paint: Color4f, alpha: f32) -> Color4f {
    let mut out = [0.0; 4];
    for i in 0..4 { out[i] = mix_channel(mode, curr[i], paint[i], alpha); }
    if mode == 6 { out[3] = curr[3] * (1.0 - alpha.clamp(0.0, 1.0)); }
    if mode == 7 { out[3] = curr[3] + paint[3] * alpha.clamp(0.0, 1.0); }
    out
}
/// Non-accumulate strokes clip each channel between original and the
/// full-strength test blend; lock-alpha restores current alpha.
pub fn vpaint_blend(brush: &BrushSettings, accumulate: bool, curr: Color4f, orig: Color4f,
                    paint: Color4f, alpha: f32, brush_alpha_value: f32) -> Color4f {
    let mut blend = mix_colors(brush.blend_mode, curr, paint, alpha);
    if !accumulate {
        let test = mix_colors(brush.blend_mode, orig, paint, brush_alpha_value);
        for i in 0..4 {
            blend[i] = if test[i] < orig[i] {
                blend[i].clamp(test[i], orig[i])
            } else {
                blend[i].clamp(orig[i], test[i])
            };
        }
    }
    if brush.flag & BRUSH_LOCK_ALPHA != 0 && brush.blend_mode != 6 && brush.blend_mode != 7 {
        blend[3] = curr[3];
    }
    blend
}
#[derive(Clone, Debug, Default)]
pub struct VPaintData {
    pub corner_domain: bool,
    pub byte_type: bool,
    pub is_texbrush: bool,
    pub smear_prev: Vec<Color4f>,
    pub smear_curr: Vec<Color4f>,
    pub prev_colors: Vec<Color4f>,
    pub stroke_buffer: Vec<Color4f>,
}
impl VPaintData {
    pub fn init(brush: &BrushSettings, accumulate: bool, colors: &[Color4f],
                corner_domain: bool, byte_type: bool) -> Self {
        let mut data = VPaintData {
            corner_domain, byte_type,
            is_texbrush: brush.vertex_brush_type != VertexBrushType::Blur && brush.has_texture,
            ..Default::default()
        };
        if brush.vertex_brush_type == VertexBrushType::Smear {
            data.smear_prev = colors.to_vec();
            data.smear_curr = colors.to_vec();
        }
        if !accumulate {
            data.prev_colors = vec![[0.0; 4]; colors.len()];
            data.stroke_buffer = vec![[0.0; 4]; colors.len()];
        }
        data
    }
}
/// One stroke dab on one element, accumulate or stroke-buffer path.
pub fn vpaint_blend_stroke(brush: &BrushSettings, accumulate: bool, data: &mut VPaintData,
                           colors: &mut [Color4f], mark_color: Color4f, mark_alpha: f32,
                           brush_strength: f32, index: usize) {
    if index >= colors.len() { return; }
    let result = if !accumulate {
        if is_zero_f(data.prev_colors[index]) {
            data.prev_colors[index] = colors[index];
        }
        if is_zero_f(data.stroke_buffer[index]) {
            data.stroke_buffer[index] = colors[index];
            data.stroke_buffer[index][3] = 0.0;
        }
        let buf_alpha = data.stroke_buffer[index][3];
        data.stroke_buffer[index] =
            mix_colors(0, mark_color, data.stroke_buffer[index], buf_alpha);
        vpaint_blend(brush, false, colors[index], data.prev_colors[index],
                     data.stroke_buffer[index], mark_alpha, brush_strength)
    } else {
        vpaint_blend(brush, true, colors[index], [0.0; 4], mark_color, mark_alpha, brush_strength)
    };
    colors[index] = result;
}
pub fn filter_factors_with_selection(select: &[bool], factors: &mut [f32]) {
    for (i, f) in factors.iter_mut().enumerate() {
        if !select.get(i).copied().unwrap_or(true) { *f = 0.0; }
    }
}
/// Blur: move each color toward the neighbor average by its factor.
pub fn do_brush_blur(colors: &mut [Color4f], adjacency: &[Vec<i32>], factors: &[f32]) {
    let prev = colors.to_vec();
    for i in 0..colors.len() {
        let ns = adjacency.get(i).map(|a| a.as_slice()).unwrap_or(&[]);
        if ns.is_empty() || factors.get(i).copied().unwrap_or(0.0) == 0.0 { continue; }
        let mut avg = [0.0; 4];
        for &n in ns {
            if let Some(c) = prev.get(n as usize) {
                for k in 0..4 { avg[k] += c[k]; }
            }
        }
        for k in 0..4 { avg[k] /= ns.len() as f32; }
        colors[i] = mix_colors(0, prev[i], avg, factors[i]);
    }
}
/// Smear: drag previous-step colors along; prev/curr swap each step.
pub fn do_brush_smear(data: &mut VPaintData, colors: &mut [Color4f],
                      source_index: &[i32], factors: &[f32]) {
    for i in 0..colors.len() {
        let src = source_index.get(i).copied().unwrap_or(i as i32);
        if let Some(c) = data.smear_prev.get(src as usize).copied() {
            colors[i] = mix_colors(0, colors[i], c, factors.get(i).copied().unwrap_or(0.0));
        }
    }
    data.smear_curr = colors.to_vec();
    std::mem::swap(&mut data.smear_prev, &mut data.smear_curr);
}
#[derive(Clone, Copy, Debug, Default)]
pub struct AverageAccum { pub len: f32, pub value: [f32; 3] }
/// Average brush color: squared channels (sqrt-encoding compensation),
/// weighted by face count per vert, sqrt back at the end.
pub fn calculate_average_color(colors: &[Color4f], face_counts: &[usize],
                               in_brush: &[bool]) -> Color4f {
    let mut accum = AverageAccum::default();
    for (i, c) in colors.iter().enumerate() {
        accum.len += face_counts.get(i).copied().unwrap_or(0) as f32;
        if in_brush.get(i).copied().unwrap_or(false) {
            for k in 0..3 { accum.value[k] += c[k] * c[k]; }
        }
    }
    if accum.len == 0.0 { return [0.0, 0.0, 0.0, 1.0]; }
    let mut out = [0.0, 0.0, 0.0, 1.0];
    for k in 0..3 { out[k] = (accum.value[k] / accum.len).sqrt(); }
    out
}
/// Texture color/alpha: 3D mapping samples at position, view mapping at
/// projected coords; failed projection yields zero.
pub fn paint_and_tex_color_alpha(map_mode_3d: bool, projected: Option<[f32; 2]>,
                                 sample: &dyn Fn(Float3) -> Color4f, co: Float3) -> Color4f {
    if map_mode_3d { return sample(co); }
    match projected {
        Some(ss) => sample([ss[0], ss[1], 0.0]),
        None => [0.0; 4],
    }
}
#[derive(Clone, Copy, Debug)]
pub struct OperatorType { pub name: &'static str, pub idname: &'static str,
    pub description: &'static str, pub flag: u32 }
pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
pub const OPTYPE_BLOCKING: u32 = 1 << 2;
pub const OT_TOGGLE: OperatorType = OperatorType { name: "Vertex Paint Mode",
    idname: "PAINT_OT_vertex_paint_toggle",
    description: "Toggle the vertex paint mode in 3D view", flag: OPTYPE_REGISTER | OPTYPE_UNDO };
pub const OT_PAINT: OperatorType = OperatorType { name: "Vertex Paint",
    idname: "PAINT_OT_vertex_paint",
    description: "Paint a stroke in the active color attribute layer",
    flag: OPTYPE_UNDO | OPTYPE_BLOCKING };
pub const OT_COLOR_SET: OperatorType = OperatorType { name: "Set Vertex Colors",
    idname: "PAINT_OT_vertex_color_set",
    description: "Fill the active vertex color layer with the current paint color",
    flag: OPTYPE_REGISTER | OPTYPE_UNDO };
/// Toggle exec: enter ensures a color attribute; exit just leaves mode.
pub fn mode_toggle(in_mode: bool, mode_compat_ok: bool) -> Option<bool> {
    if !in_mode && !mode_compat_ok { return None; } // cancelled
    Some(!in_mode)
}
pub fn fill_active_color(colors: &mut [Color4f], fill: Color4f) -> bool {
    if colors.is_empty() { return false; }
    for c in colors.iter_mut() { *c = fill; }
    true
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn blend_and_toggle() {
        let brush = BrushSettings { flag: BRUSH_LOCK_ALPHA, ..Default::default() };
        let out = vpaint_blend(&brush, true, [0.0,0.0,0.0,0.25], [0.0;4],
                               [1.0,1.0,1.0,1.0], 1.0, 1.0);
        assert_eq!(out, [1.0,1.0,1.0,0.25]);
        assert!(brush_use_accumulate_ex(
            &BrushSettings { vertex_brush_type: VertexBrushType::Smear, ..Default::default() },
            ObjectMode::VertexPaint));
        assert_eq!(mode_toggle(false, false), None);
        assert_eq!(mode_toggle(true, false), Some(false));
        assert_eq!(encode_byte([1.0,0.0,0.25,1.0])[2], 128);
    }
}
