//! Vertex/weight paint internal declarations (header).
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/vw_paint_intern.hh";
pub const ORIGINAL_LINES: u32 = 59;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ObjectMode { #[default] Object, Sculpt, VertexPaint, WeightPaint,
    TexturePaint }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PaintMode { #[default] Invalid, Sculpt, Vertex, Weight, Texture }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BrushSettings { pub angle: f32, pub use_anchored: bool,
    pub accumulate: bool, pub size: f32, pub alpha: f32,
    pub size_pressure: bool, pub alpha_pressure: bool, pub invert: bool }
impl Default for BrushSettings {
    fn default() -> Self { Self { angle: 0.0, use_anchored: false,
        accumulate: false, size: 50.0, alpha: 1.0, size_pressure: false,
        alpha_pressure: false, invert: false } }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VPaintSettings { pub brush: BrushSettings, pub mode: ObjectMode,
    pub use_normal_falloff: bool, pub spray: bool }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StrokeCache { pub radius: f32, pub alpha: f32, pub pressure: f32,
    pub location: [f32;3], pub normal: [f32;3], pub smooth_stroke: bool,
    pub prev_brush: Option<BrushSettings> }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StrokeToggleSettings { pub invert: bool, pub smooth: bool,
    pub prev_brush_alpha: f32 }
/// Angle falloff test: passes when the angle cosine is within the brush
/// angle cone (anchored brushes always pass).
pub fn test_brush_angle_falloff(brush: &BrushSettings, angle_cos: f32) -> bool {
    if brush.use_anchored { return true; }
    angle_cos >= brush.angle.cos()
}
pub fn use_normal(vp: &VPaintSettings) -> bool { vp.use_normal_falloff }
pub fn brush_use_accumulate_ex(brush: &BrushSettings, ob_mode: ObjectMode) -> bool {
    brush.accumulate && matches!(ob_mode,
        ObjectMode::VertexPaint | ObjectMode::WeightPaint | ObjectMode::Sculpt)
}
pub fn brush_use_accumulate(vp: &VPaintSettings) -> bool {
    brush_use_accumulate_ex(&vp.brush, vp.mode)
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BrushAlphaData { pub size_pressure: f32, pub alpha_value: f32,
    pub alpha_pressure: f32 }
pub fn get_brush_alpha_data(brush: &BrushSettings, pressure: f32) -> BrushAlphaData {
    BrushAlphaData {
        size_pressure: if brush.size_pressure { pressure } else { 1.0 },
        alpha_value: brush.alpha,
        alpha_pressure: if brush.alpha_pressure { pressure } else { 1.0 },
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StrokeInit { pub initialized: bool, pub toggle: StrokeToggleSettings }
pub fn init_stroke(invert: bool) -> StrokeInit {
    StrokeInit { initialized: true,
        toggle: StrokeToggleSettings { invert, ..Default::default() } }
}
pub fn create_toggle_settings(invert: bool, smooth: bool,
                              brush_alpha: f32) -> StrokeToggleSettings {
    StrokeToggleSettings { invert, smooth, prev_brush_alpha: brush_alpha }
}
/// Average normal of the verts under the brush, weighted by factors.
pub fn update_sculpt_normal(normals: &[[f32;3]], factors: &[f32]) -> [f32;3] {
    let mut sum = [0.0f32; 3];
    for (i, n) in normals.iter().enumerate() {
        let f = factors.get(i).copied().unwrap_or(0.0);
        for a in 0..3 { sum[a] += n[a] * f; }
    }
    let l = (sum[0]*sum[0] + sum[1]*sum[1] + sum[2]*sum[2]).sqrt();
    if l > 0.0 { [sum[0]/l, sum[1]/l, sum[2]/l] } else { [0.0;3] }
}
pub fn mode_toggle_poll_test(has_object: bool, is_mesh: bool,
                             mode: ObjectMode) -> bool {
    has_object && is_mesh && matches!(mode,
        ObjectMode::VertexPaint | ObjectMode::WeightPaint | ObjectMode::Object)
}
pub fn smooth_brush_toggle_off(cache: &mut StrokeCache) {
    cache.smooth_stroke = false;
    cache.prev_brush = None;
}
pub fn smooth_brush_toggle_on(cache: &mut StrokeCache,
                              toggle: &mut StrokeToggleSettings,
                              brush: BrushSettings) {
    cache.prev_brush = Some(brush);
    cache.smooth_stroke = true;
    toggle.smooth = true;
    toggle.prev_brush_alpha = brush.alpha;
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CacheVariants { pub location: [f32;3], pub pressure: f32,
    pub radius: f32, pub alpha: f32 }
pub fn update_cache_variants(location: [f32;3], pressure: f32,
    brush: &BrushSettings) -> CacheVariants {
    let data = get_brush_alpha_data(brush, pressure);
    CacheVariants { location, pressure,
        radius: brush.size * data.size_pressure,
        alpha: data.alpha_value * data.alpha_pressure }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CacheInvariants { pub mval: [f32;2], pub accumulate: bool,
    pub use_normal: bool }
pub fn update_cache_invariants(vp: &VPaintSettings, mval: [f32;2]) -> CacheInvariants {
    CacheInvariants { mval, accumulate: brush_use_accumulate(vp),
                      use_normal: use_normal(vp) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn declarations_behave() {
        let brush = BrushSettings { angle: 0.5, accumulate: true, ..Default::default() };
        assert!(test_brush_angle_falloff(&brush, 0.9));
        assert!(!test_brush_angle_falloff(&brush, 0.0));
        assert!(brush_use_accumulate_ex(&brush, ObjectMode::WeightPaint));
        assert!(!brush_use_accumulate_ex(&brush, ObjectMode::TexturePaint));
        let vp = VPaintSettings { brush, mode: ObjectMode::VertexPaint,
                                  use_normal_falloff: true, spray: false };
        assert!(use_normal(&vp));
        assert_eq!(update_cache_invariants(&vp, [1.0, 2.0]).mval, [1.0, 2.0]);
        assert_eq!(update_sculpt_normal(&[[0.0,0.0,2.0]], &[1.0]), [0.0,0.0,1.0]);
        let mut cache = StrokeCache::default();
        let mut toggle = StrokeToggleSettings::default();
        smooth_brush_toggle_on(&mut cache, &mut toggle, brush);
        assert!(cache.smooth_stroke);
        smooth_brush_toggle_off(&mut cache);
        assert!(!cache.smooth_stroke && cache.prev_brush.is_none());
    }
}
