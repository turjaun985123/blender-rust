//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_brush.hh` (commit 7d892b4e).
//! Brush settings, falloff curves, unified paint settings.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_brush.hh";
pub const ORIGINAL_LINES: u32 = 297;
pub const STATUS: &str = "written-partial: Brush/Paint reduced to size/strength/color/curve fields; texture sampling is a procedural stand-in, radial-control image is a byte buffer";

/// Paint mode (duplicated minimal form).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum PaintMode {
    Sculpt = 0, VertexPaint = 1, WeightPaint = 2, TexturePaint = 3,
    Gpencil = 4, CurvesSculpt = 5,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ObjectMode {
    Object = 1 << 0, Edit = 1 << 1, Sculpt = 1 << 2, VertexPaint = 1 << 3,
    WeightPaint = 1 << 4, TexturePaint = 1 << 5, ParticleEdit = 1 << 6,
    GpencilSculpt = 1 << 9, CurvesSculpt = 1 << 11,
}
/// Falloff curve preset (DNA `eBrushCurvePreset`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum BrushCurvePreset {
    Custom = 0, Smooth = 1, Sphere = 2, Root = 3, Sharp = 4, Lin = 5,
    Pow4 = 6, Pow2 = 7, InvSquare = 8, Constant = 9,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum CurveMappingPreset { BlackWhite = 0, Smooth = 1, Sharp = 2, Max = 3 }
/// Texture slot stand-in (DNA `MTex` reduced).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MTex {
    pub texture_name: String,
    pub ofs: [f32; 3],
    pub size: [f32; 3],
    pub tex_flag: i16,
}
#[derive(Clone, Debug)]
pub struct Brush {
    pub name: String,
    pub ob_mode: ObjectMode,
    pub size: i32,
    pub alpha: f32,
    pub weight: f32,
    pub unprojected_radius: f32,
    pub curve_preset: BrushCurvePreset,
    /// Custom falloff samples, x in [0,1] to strength.
    pub curve_samples: Vec<f32>,
    pub rgb: [f32; 3],
    pub secondary_rgb: [f32; 3],
    pub jitter: f32,
    pub input_samples: i32,
    pub flag: i32,
    pub mask_texture: Option<MTex>,
    pub color_texture: Option<MTex>,
    pub has_cube_tip: bool,
    pub unsaved_changes: bool,
    pub color_jitter_hue: f32,
    pub color_jitter_saturation: f32,
    pub color_jitter_value: f32,
    pub normal_weight: f32,
    pub tip_roundness: f32,
}
impl Default for Brush {
    fn default() -> Self {
        Self { name: String::new(), ob_mode: ObjectMode::Sculpt, size: 50, alpha: 1.0,
            weight: 1.0, unprojected_radius: 0.5, curve_preset: BrushCurvePreset::Smooth,
            curve_samples: Vec::new(), rgb: [1.0; 3], secondary_rgb: [0.0; 3],
            jitter: 0.0, input_samples: 1, flag: 0, mask_texture: None,
            color_texture: None, has_cube_tip: false, unsaved_changes: false,
            color_jitter_hue: 0.0, color_jitter_saturation: 0.0, color_jitter_value: 0.0,
            normal_weight: 1.0, tip_roundness: 1.0 }
    }
}
/// Brush flag bits (DNA `BRUSH_*`, subset).
pub mod brush_flag {
    pub const USE_UNIFIED_SIZE: i32 = 1 << 0;
    pub const USE_UNIFIED_STRENGTH: i32 = 1 << 1;
    pub const USE_UNIFIED_COLOR: i32 = 1 << 2;
    pub const LOCK_SIZE: i32 = 1 << 3;
    pub const ALPHA_PRESSURE: i32 = 1 << 4;
    pub const SIZE_PRESSURE: i32 = 1 << 5;
}
#[derive(Clone, Debug, Default)]
pub struct UnifiedPaintSettings {
    pub size: i32,
    pub alpha: f32,
    pub weight: f32,
    pub rgb: [f32; 3],
    pub secondary_rgb: [f32; 3],
    pub unprojected_radius: f32,
    pub input_samples: i32,
    pub flag: i32,
}
#[derive(Clone, Debug, Default)]
pub struct Paint {
    pub unified: UnifiedPaintSettings,
    pub brush_name: String,
    pub paint_mode: Option<PaintMode>,
    pub rng_state: u64,
}
impl Paint {
    fn next_rand(&mut self) -> f32 {
        let mut x = if self.rng_state == 0 { 0x9e37_79b9 } else { self.rng_state };
        x ^= x << 13; x ^= x >> 7; x ^= x << 17;
        self.rng_state = x;
        (x >> 40) as f32 / (1u64 << 24) as f32
    }
}
#[derive(Clone, Debug, Default)]
pub struct Main { pub brushes: Vec<Brush> }
#[derive(Clone, Debug, Default)]
pub struct ImBuf { pub width: u32, pub height: u32, pub pixels: Vec<u8> }

pub fn bke_brush_system_init() {}
pub fn bke_brush_system_exit() {}
pub fn bke_brush_add(bmain: &mut Main, name: &str, ob_mode: ObjectMode) -> usize {
    bmain.brushes.push(Brush { name: name.to_owned(), ob_mode, ..Default::default() });
    bmain.brushes.len() - 1
}
pub fn bke_brush_delete(bmain: &mut Main, brush_name: &str) -> bool {
    let before = bmain.brushes.len();
    bmain.brushes.retain(|b| b.name != brush_name);
    bmain.brushes.len() != before
}
pub fn bke_brush_duplicate(bmain: &mut Main, brush: &Brush) -> usize {
    let mut copy = brush.clone();
    copy.name = format!("{}.001", brush.name);
    bmain.brushes.push(copy);
    bmain.brushes.len() - 1
}
pub fn bke_brush_init_gpencil_settings(brush: &mut Brush) {
    brush.size = 25;
    brush.alpha = 1.0;
    brush.curve_preset = BrushCurvePreset::Smooth;
}
pub fn bke_brush_init_mesh_automasking_settings(_brush: &mut Brush) {}
pub fn bke_brush_init_curves_sculpt_settings(brush: &mut Brush) {
    brush.size = 50;
    brush.curve_preset = BrushCurvePreset::Smooth;
}
pub fn bke_brush_tag_unsaved_changes(brush: &mut Brush) { brush.unsaved_changes = true; }
/// Jitter a dab position by the brush jitter amount.
pub fn bke_brush_jitter_pos(paint: &mut Paint, brush: &Brush, pos: [f32; 2]) -> [f32; 2] {
    if brush.jitter <= 0.0 { return pos; }
    let angle = paint.next_rand() * std::f32::consts::TAU;
    let radius = paint.next_rand().sqrt() * brush.jitter * brush.size as f32;
    [pos[0] + angle.cos() * radius, pos[1] + angle.sin() * radius]
}
pub fn bke_brush_randomize_texture_coords(paint: &mut Paint, _mask: bool) {
    paint.rng_state = paint.rng_state.wrapping_add(0x9e37_79b9_7f4a_7c15);
}
pub fn bke_brush_curve_preset(brush: &mut Brush, preset: CurveMappingPreset) {
    brush.curve_preset = match preset {
        CurveMappingPreset::Smooth => BrushCurvePreset::Smooth,
        CurveMappingPreset::Sharp => BrushCurvePreset::Sharp,
        _ => BrushCurvePreset::Custom,
    };
    brush.curve_samples.clear();
}
pub mod brush {
    use super::Brush;
    pub fn curves_ensure(brush: &mut Brush) {
        if brush.curve_samples.is_empty() {
            brush.curve_samples = (0..=16).map(|i| {
                super::bke_brush_curve_strength_preset(brush.curve_preset, i as f32 / 16.0, 1.0)
            }).collect();
        }
    }
    pub fn common_pressure_curves_init(brush: &mut Brush) { curves_ensure(brush); }
    pub fn normal_weight_get(brush: &Brush, invert: bool) -> f32 {
        if invert { 1.0 - brush.normal_weight } else { brush.normal_weight }
    }
    pub fn tip_rotation_get(_paint: &super::Paint, _brush: &Brush) -> f32 { 0.0 }
    pub fn implements_3d_texture_paint(brush: &Brush) -> bool {
        brush.color_texture.is_some()
    }
    pub fn supports_dyntopo(brush: &Brush) -> bool {
        brush.ob_mode == super::ObjectMode::Sculpt
    }
}
/// Fill `factors` with falloff values for `preset`.
pub fn bke_brush_calc_curve_factors(preset: BrushCurvePreset, factors: &mut [f32]) {
    let n = factors.len().max(1);
    for (i, factor) in factors.iter_mut().enumerate() {
        *factor = bke_brush_curve_strength_preset(preset, i as f32 / n as f32, 1.0);
    }
}
/// Falloff strength at normalized distance `p / len` for a preset.
pub fn bke_brush_curve_strength_preset(preset: BrushCurvePreset, p: f32, len: f32) -> f32 {
    if len <= 0.0 { return 0.0; }
    let x = (p / len).clamp(0.0, 1.0);
    match preset {
        BrushCurvePreset::Custom => 1.0 - x,
        BrushCurvePreset::Smooth => {
            let t = 1.0 - x;
            t * t * (3.0 - 2.0 * t)
        }
        BrushCurvePreset::Sphere => (1.0 - x * x).max(0.0).sqrt(),
        BrushCurvePreset::Root => (1.0 - x).sqrt(),
        BrushCurvePreset::Sharp => (1.0 - x).powi(4),
        BrushCurvePreset::Lin => 1.0 - x,
        BrushCurvePreset::Pow4 => (1.0 - x * x).powi(2),
        BrushCurvePreset::Pow2 => 1.0 - x * x,
        BrushCurvePreset::InvSquare => 1.0 / (1.0 + 9.0 * x * x),
        BrushCurvePreset::Constant => 1.0,
    }
}
pub fn bke_brush_curve_strength(brush: &Brush, p: f32, len: f32) -> f32 {
    if brush.curve_preset == BrushCurvePreset::Custom && !brush.curve_samples.is_empty() {
        if len <= 0.0 { return 0.0; }
        let x = (p / len).clamp(0.0, 1.0) * (brush.curve_samples.len() - 1) as f32;
        let i = x.floor() as usize;
        let frac = x - i as f32;
        let a = brush.curve_samples[i];
        let b = brush.curve_samples[(i + 1).min(brush.curve_samples.len() - 1)];
        return a + (b - a) * frac;
    }
    bke_brush_curve_strength_preset(brush.curve_preset, p, len)
}
pub fn bke_brush_curve_strength_clamped(brush: &Brush, p: f32, len: f32) -> f32 {
    bke_brush_curve_strength(brush, p, len).clamp(0.0, 1.0)
}
/// Procedural texture sample stand-in (checker in texture space).
pub fn bke_brush_sample_tex_3d(_paint: &Paint, brush: &Brush, co: [f32; 3]) -> f32 {
    let Some(tex) = &brush.color_texture else { return 1.0 };
    let cell = |v: f32, ofs: f32, size: f32| ((v + ofs) * size.max(1e-6)).floor() as i32;
    let parity = cell(co[0], tex.ofs[0], tex.size[0])
        + cell(co[1], tex.ofs[1], tex.size[1])
        + cell(co[2], tex.ofs[2], tex.size[2]);
    if parity.rem_euclid(2) == 0 { 1.0 } else { 0.0 }
}
pub fn bke_brush_sample_masktex(paint: &Paint, brush: &Brush, co: [f32; 3]) -> f32 {
    if brush.mask_texture.is_none() { 1.0 } else { bke_brush_sample_tex_3d(paint, brush, co) }
}
pub fn bke_brush_mask_texture_get(brush: &Brush, _paint_mode: PaintMode) -> Option<&MTex> {
    brush.mask_texture.as_ref()
}
pub fn bke_brush_color_texture_get(brush: &Brush, _paint_mode: PaintMode) -> Option<&MTex> {
    brush.color_texture.as_ref()
}
/// Radial-control preview image: falloff disc.
pub fn bke_brush_gen_radial_control_imbuf(brush: &Brush, _secondary: bool, _display_gradient: bool) -> ImBuf {
    let size = 64u32;
    let mut pixels = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        for x in 0..size {
            let dx = (x as f32 / size as f32) * 2.0 - 1.0;
            let dy = (y as f32 / size as f32) * 2.0 - 1.0;
            let dist = (dx * dx + dy * dy).sqrt();
            let strength = bke_brush_curve_strength_clamped(brush, dist, 1.0);
            let i = ((y * size + x) * 4) as usize;
            pixels[i] = (brush.rgb[0] * strength * 255.0) as u8;
            pixels[i + 1] = (brush.rgb[1] * strength * 255.0) as u8;
            pixels[i + 2] = (brush.rgb[2] * strength * 255.0) as u8;
            pixels[i + 3] = (strength * 255.0) as u8;
        }
    }
    ImBuf { width: size, height: size, pixels }
}
pub fn bke_brush_use_unified_size(_paint: &Paint, brush: &Brush) -> bool {
    brush.flag & brush_flag::USE_UNIFIED_SIZE != 0
}
pub fn bke_brush_use_unified_strength(_paint: &Paint, brush: &Brush) -> bool {
    brush.flag & brush_flag::USE_UNIFIED_STRENGTH != 0
}
pub fn bke_brush_use_unified_color(_paint: &Paint, brush: &Brush) -> bool {
    brush.flag & brush_flag::USE_UNIFIED_COLOR != 0
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BrushColorJitterSettings {
    pub hue: f32,
    pub saturation: f32,
    pub value: f32,
}
pub fn bke_brush_color_get(paint: &Paint, brush: &Brush) -> [f32; 3] {
    if bke_brush_use_unified_color(paint, brush) { paint.unified.rgb } else { brush.rgb }
}
pub fn bke_brush_color_jitter_get_settings(paint: &Paint, brush: &Brush) -> Option<BrushColorJitterSettings> {
    let _ = paint;
    if brush.color_jitter_hue == 0.0 && brush.color_jitter_saturation == 0.0
        && brush.color_jitter_value == 0.0 {
        None
    } else {
        Some(BrushColorJitterSettings {
            hue: brush.color_jitter_hue,
            saturation: brush.color_jitter_saturation,
            value: brush.color_jitter_value,
        })
    }
}
pub fn bke_brush_secondary_color_get(paint: &Paint, brush: &Brush) -> [f32; 3] {
    if bke_brush_use_unified_color(paint, brush) { paint.unified.secondary_rgb } else { brush.secondary_rgb }
}
pub fn bke_brush_color_set(paint: &mut Paint, brush: &mut Brush, color: [f32; 3]) {
    brush.rgb = color;
    if bke_brush_use_unified_color(paint, brush) { paint.unified.rgb = color; }
}
pub fn bke_brush_color_sync_legacy(brush: &mut Brush) { brush.unsaved_changes = true; }
pub fn bke_brush_color_sync_legacy_ups(_ups: &mut UnifiedPaintSettings) {}
pub fn bke_brush_size_get(paint: &Paint, brush: &Brush) -> i32 {
    if bke_brush_use_unified_size(paint, brush) { paint.unified.size } else { brush.size }
}
pub fn bke_brush_size_set(paint: &mut Paint, brush: &mut Brush, size: i32) {
    brush.size = size;
    if bke_brush_use_unified_size(paint, brush) { paint.unified.size = size; }
}
pub fn bke_brush_radius_get(paint: &Paint, brush: &Brush) -> f32 {
    bke_brush_size_get(paint, brush) as f32 * 0.5
}
pub fn bke_brush_unprojected_size_get(paint: &Paint, brush: &Brush) -> f32 {
    if bke_brush_use_unified_size(paint, brush) {
        paint.unified.unprojected_radius * 2.0
    } else { brush.unprojected_radius * 2.0 }
}
pub fn bke_brush_unprojected_size_set(paint: &mut Paint, brush: &mut Brush, unprojected_size: f32) {
    brush.unprojected_radius = unprojected_size * 0.5;
    if bke_brush_use_unified_size(paint, brush) {
        paint.unified.unprojected_radius = unprojected_size * 0.5;
    }
}
pub fn bke_brush_unprojected_radius_get(paint: &Paint, brush: &Brush) -> f32 {
    bke_brush_unprojected_size_get(paint, brush) * 0.5
}
pub fn bke_brush_alpha_get(paint: &Paint, brush: &Brush) -> f32 {
    if bke_brush_use_unified_strength(paint, brush) { paint.unified.alpha } else { brush.alpha }
}
pub fn bke_brush_alpha_set(paint: &mut Paint, brush: &mut Brush, alpha: f32) {
    brush.alpha = alpha;
    if bke_brush_use_unified_strength(paint, brush) { paint.unified.alpha = alpha; }
}
pub fn bke_brush_weight_get(paint: &Paint, brush: &Brush) -> f32 {
    if bke_brush_use_unified_strength(paint, brush) { paint.unified.weight } else { brush.weight }
}
pub fn bke_brush_weight_set(paint: &mut Paint, brush: &mut Brush, value: f32) {
    brush.weight = value;
    if bke_brush_use_unified_strength(paint, brush) { paint.unified.weight = value; }
}
pub fn bke_brush_input_samples_get(paint: &Paint, brush: &Brush) -> i32 {
    if bke_brush_use_unified_size(paint, brush) { paint.unified.input_samples } else { brush.input_samples }
}
pub fn bke_brush_input_samples_set(paint: &mut Paint, brush: &mut Brush, value: i32) {
    brush.input_samples = value;
    if bke_brush_use_unified_size(paint, brush) { paint.unified.input_samples = value; }
}
pub fn bke_brush_use_locked_size(_paint: &Paint, brush: &Brush) -> bool {
    brush.flag & brush_flag::LOCK_SIZE != 0
}
pub fn bke_brush_use_alpha_pressure(brush: &Brush) -> bool {
    brush.flag & brush_flag::ALPHA_PRESSURE != 0
}
pub fn bke_brush_use_size_pressure(brush: &Brush) -> bool {
    brush.flag & brush_flag::SIZE_PRESSURE != 0
}
pub fn bke_brush_scale_unprojected_size(unprojected_size: &mut f32, scale: f32) {
    *unprojected_size *= scale;
}
pub fn bke_brush_scale_size(brush_size: &mut i32, scale: f32) {
    *brush_size = ((*brush_size as f32 * scale).round() as i32).max(1);
}
pub fn bke_brush_has_cube_tip(brush: &Brush, _paint_mode: PaintMode) -> bool {
    brush.has_cube_tip
}
pub fn bke_brush_debug_print_state(brush: &Brush) -> String {
    format!("Brush {} size={} alpha={} preset={:?}", brush.name, brush.size, brush.alpha, brush.curve_preset)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn falloff_and_unified() {
        assert_eq!(bke_brush_curve_strength_preset(BrushCurvePreset::Constant, 0.5, 1.0), 1.0);
        assert_eq!(bke_brush_curve_strength_preset(BrushCurvePreset::Lin, 0.25, 1.0), 0.75);
        assert_eq!(bke_brush_curve_strength_preset(BrushCurvePreset::Smooth, 0.0, 1.0), 1.0);
        let mut paint = Paint::default();
        paint.unified.size = 100;
        let mut brush = Brush { flag: brush_flag::USE_UNIFIED_SIZE, ..Default::default() };
        assert_eq!(bke_brush_size_get(&paint, &brush), 100);
        bke_brush_size_set(&mut paint, &mut brush, 80);
        assert_eq!(paint.unified.size, 80);
        let imbuf = bke_brush_gen_radial_control_imbuf(&brush, false, false);
        assert_eq!(imbuf.pixels.len(), 64 * 64 * 4);
    }
}
