//! Rust port of `source/blender/blenkernel/intern/brush.cc`.
//! Brush datablock defaults, unified paint settings accessors, distance
//! falloff presets, pressure-curve bookkeeping, texture sampling
//! coordinate transforms (evaluator supplied by caller), jitter RNG,
//! radial-control image generation, and sculpt-brush capability tables.
//! Omitted (named): blend-file IO, preview images, asset metadata,
//! library make-local/duplicate ID remapping, RE_texture_evaluate /
//! ImBuf allocation, debug-print of DNA diffs.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/brush.cc";
pub const ORIGINAL_LINES: u32 = 2204;
pub const STATUS: &str = "written-partial";

pub const MAX_BRUSH_PIXEL_DIAMETER: i32 = 5000;

// Brush flags (subset used by this file's logic).
pub const BRUSH_ALPHA_PRESSURE: u32 = 1 << 0;
pub const BRUSH_SIZE_PRESSURE: u32 = 1 << 1;
pub const BRUSH_JITTER_PRESSURE: u32 = 1 << 2;
pub const BRUSH_HARDNESS_PRESSURE: u32 = 1 << 3;
pub const BRUSH_SMOOTH_PRESSURE: u32 = 1 << 4;
pub const BRUSH_SPACING_PRESSURE: u32 = 1 << 5;
pub const BRUSH_OFFSET_PRESSURE: u32 = 1 << 6;
pub const BRUSH_LOCK_SIZE: u32 = 1 << 7;
pub const BRUSH_ABSOLUTE_JITTER: u32 = 1 << 8;
pub const BRUSH_SPACE_ATTEN: u32 = 1 << 9;
pub const BRUSH_JITTER_COLOR: u32 = 1 << 0; // flag2
pub const BRUSH_AREA_RADIUS_PRESSURE: u32 = 1 << 1; // flag2
pub const BRUSH_PAINT_FLOW_PRESSURE: u32 = 1 << 0; // paint_flags
pub const BRUSH_PAINT_WET_MIX_PRESSURE: u32 = 1 << 1;
pub const BRUSH_PAINT_WET_PERSISTENCE_PRESSURE: u32 = 1 << 2;
pub const BRUSH_PAINT_DENSITY_PRESSURE: u32 = 1 << 3;

pub const BRUSH_USE_UNIFIED_PAINT_SIZE: u32 = 1 << 0;
pub const BRUSH_USE_UNIFIED_PAINT_ALPHA: u32 = 1 << 1;
pub const BRUSH_USE_UNIFIED_PAINT_COLOR: u32 = 1 << 2;
pub const BRUSH_USE_UNIFIED_PAINT_WEIGHT: u32 = 1 << 3;
pub const BRUSH_USE_UNIFIED_PAINT_INPUT_SAMPLES: u32 = 1 << 4;
pub const UNIFIED_PAINT_BRUSH_LOCK_SIZE: u32 = 1 << 0;
pub const UNIFIED_PAINT_COLOR_JITTER: u32 = 1 << 1;

// Object modes (subset).
pub const OB_MODE_SCULPT: u32 = 1 << 0;
pub const OB_MODE_WEIGHT_PAINT: u32 = 1 << 1;
pub const OB_MODE_VERTEX_PAINT: u32 = 1 << 2;
pub const OB_MODE_TEXTURE_PAINT: u32 = 1 << 3;
pub const OB_MODE_SCULPT_CURVES: u32 = 1 << 4;
pub const OB_MODE_PAINT_GREASE_PENCIL: u32 = 1 << 5;
pub const OB_MODE_SCULPT_GREASE_PENCIL: u32 = 1 << 6;
pub const OB_MODE_WEIGHT_GREASE_PENCIL: u32 = 1 << 7;
pub const OB_MODE_VERTEX_GREASE_PENCIL: u32 = 1 << 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurvePreset { Custom, Sharp, Smooth, Smoother, Root, Lin,
                       Constant, Sphere, Pow4, InvSquare }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaintMode { Sculpt, Image, Vertex, Weight, Gpencil, Curves }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapMode { View, Tiled, Random, Stencil, ThreeD }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaskPressure { None, Cutoff, Ramp }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrokeMethod { Space, Anchored, DragDot, Line, Curve, Airbrush }

/// Piecewise-linear curve standing in for CurveMapping (points sorted).
#[derive(Clone, Debug, PartialEq)]
pub struct CurveMapping { pub points: Vec<(f32,f32)>, pub preset: CurvePreset }
impl CurveMapping {
    pub fn identity() -> Self {
        Self { points: vec![(0.0,0.0),(1.0,1.0)], preset: CurvePreset::Custom } }
    pub fn inverted() -> Self {
        Self { points: vec![(0.0,1.0),(1.0,0.0)], preset: CurvePreset::Custom } }
    pub fn evaluate(&self, x: f32) -> f32 {
        if self.points.is_empty() { return x; }
        if x <= self.points[0].0 { return self.points[0].1; }
        for w in self.points.windows(2) {
            if x <= w[1].0 {
                let span = w[1].0 - w[0].0;
                let t = if span > 0.0 { (x - w[0].0)/span } else { 0.0 };
                return w[0].1 + t*(w[1].1 - w[0].1);
            }
        }
        self.points.last().unwrap().1
    }
    /// Negative-slope preset reset (falloff curves go 1 -> 0).
    pub fn reset_preset(&mut self, preset: CurvePreset) {
        self.preset = preset;
        self.points = (0..=16).map(|i| {
            let x = i as f32/16.0;
            (x, curve_strength_preset(preset, None, x, 1.0))
        }).collect();
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MTex {
    pub has_texture: bool,
    pub brush_map_mode: MapMode,
    pub stencil_angle: f32,
}
impl Default for MTex {
    fn default() -> Self { Self { has_texture:false,
        brush_map_mode: MapMode::View, stencil_angle: 0.0 } }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GpencilSettings {
    pub draw_smoothlvl: i32, pub flag: u32, pub draw_strength: f32,
    pub draw_jitter: f32, pub material: Option<u64>,
    pub material_alt: Option<u64>, pub material_pinned: bool,
    pub curves: Vec<Option<CurveMapping>>, // 9 sensitivity/rand curves
}
pub const GP_BRUSH_USE_PRESSURE: u32 = 1 << 0;
pub const GP_BRUSH_USE_JITTER_PRESSURE: u32 = 1 << 1;

#[derive(Clone, Debug, PartialEq)]
pub struct CurvesSculptSettings {
    pub flag: u32, pub add_amount: i32, pub points_per_curve: i32,
    pub minimum_length: f32, pub curve_length: f32, pub curve_radius: f32,
    pub density_add_attempts: i32,
    pub curve_parameter_falloff: Option<CurveMapping>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct MeshAutomaskingSettings {
    pub cavity_curve: Option<CurveMapping>,
}

#[derive(Clone, Debug)]
pub struct Brush {
    pub name: String,
    pub ob_mode: u32,
    pub linked: bool,
    pub has_unsaved_changes: bool,
    pub fake_user: bool,
    pub paint_curve: Option<u64>,
    pub blend: i32,
    pub flag: u32, pub flag2: u32, pub sampling_flag: u32, pub paint_flags: u32,
    pub weight: f32, pub size: i32, pub alpha: f32, pub hardness: f32,
    pub autosmooth_factor: f32, pub topology_rake_factor: f32,
    pub crease_pinch_factor: f32, pub normal_radius_factor: f32,
    pub wet_paint_radius_factor: f32, pub area_radius_factor: f32,
    pub disconnected_distance_max: f32, pub sculpt_plane: i32,
    pub plane_offset: f32, pub normal_weight: f32, pub fill_threshold: f32,
    pub color: [f32;3], pub secondary_color: [f32;3],
    pub rgb: [f32;3], pub secondary_rgb: [f32;3], // legacy sRGB
    pub spacing: i32, pub smooth_stroke_radius: i32,
    pub smooth_stroke_factor: f32, pub rate: f32, pub jitter: f32,
    pub jitter_absolute: i32, pub input_samples: i32,
    pub texture_sample_bias: f32, pub texture_overlay_alpha: i32,
    pub mask_overlay_alpha: i32, pub cursor_overlay_alpha: i32,
    pub overlay_flags: u32, pub add_col: [f32;3], pub sub_col: [f32;3],
    pub stencil_pos: [f32;2], pub stencil_dimension: [f32;2],
    pub mask_stencil_pos: [f32;2], pub mask_stencil_dimension: [f32;2],
    pub mtex: MTex, pub mask_mtex: MTex,
    pub falloff_shape: i32, pub tip_scale_x: f32, pub tip_roundness: f32,
    pub tip_angle: f32, pub unprojected_size: f32,
    pub unified_paint_flags: u32,
    pub curve_distance_falloff_preset: CurvePreset,
    pub curve_distance_falloff: Option<CurveMapping>,
    pub automasking_cavity_curve: Option<CurveMapping>,
    pub curve_rand_hue: Option<CurveMapping>,
    pub curve_rand_saturation: Option<CurveMapping>,
    pub curve_rand_value: Option<CurveMapping>,
    pub curve_size: Option<CurveMapping>,
    pub curve_strength: Option<CurveMapping>,
    pub curve_jitter: Option<CurveMapping>,
    pub curve_hardness: Option<CurveMapping>,
    pub curve_auto_smooth: Option<CurveMapping>,
    pub curve_spacing: Option<CurveMapping>,
    pub curve_plane_offset: Option<CurveMapping>,
    pub curve_area_radius: Option<CurveMapping>,
    pub curve_flow: Option<CurveMapping>,
    pub curve_wet_mix: Option<CurveMapping>,
    pub curve_wet_persistence: Option<CurveMapping>,
    pub curve_density: Option<CurveMapping>,
    pub color_jitter_flag: u32, pub hsv_jitter: [f32;3],
    pub mask_pressure: MaskPressure,
    pub sculpt_brush_type: SculptBrushType,
    pub cloth_deform_grab: bool,
    pub stroke_method: StrokeMethod,
    pub image_brush_type: ImageBrushType,
    pub gpencil_settings: Option<GpencilSettings>,
    pub curves_sculpt_settings: Option<CurvesSculptSettings>,
    pub mesh_automasking_settings: Option<MeshAutomaskingSettings>,
    pub gradient: Option<Vec<(f32,[f32;4])>>,
}
impl Default for Brush {
    fn default() -> Self {
        // DNA defaults for the fields this file touches.
        Self {
            name: String::new(), ob_mode: 0, linked: false,
            has_unsaved_changes: false, fake_user: true, paint_curve: None,
            blend: 0, flag: BRUSH_ALPHA_PRESSURE | BRUSH_SPACE_ATTEN,
            flag2: 0, sampling_flag: 1, paint_flags: 0,
            weight: 1.0, size: 70, alpha: 1.0, hardness: 0.0,
            autosmooth_factor: 0.0, topology_rake_factor: 0.0,
            crease_pinch_factor: 0.5, normal_radius_factor: 0.5,
            wet_paint_radius_factor: 0.5, area_radius_factor: 0.5,
            disconnected_distance_max: 0.0, sculpt_plane: 0,
            plane_offset: 0.0, normal_weight: 0.0, fill_threshold: 0.0,
            color: [1.0;3], secondary_color: [0.0;3],
            rgb: [1.0;3], secondary_rgb: [0.0;3],
            spacing: 10, smooth_stroke_radius: 75, smooth_stroke_factor: 0.9,
            rate: 0.1, jitter: 0.0, jitter_absolute: 0, input_samples: 1,
            texture_sample_bias: 0.0, texture_overlay_alpha: 33,
            mask_overlay_alpha: 33, cursor_overlay_alpha: 33,
            overlay_flags: 0, add_col: [0.0;3], sub_col: [0.0;3],
            stencil_pos: [0.0;2], stencil_dimension: [0.0;2],
            mask_stencil_pos: [0.0;2], mask_stencil_dimension: [0.0;2],
            mtex: MTex::default(), mask_mtex: MTex::default(),
            falloff_shape: 0, tip_scale_x: 1.0, tip_roundness: 1.0,
            tip_angle: 0.0, unprojected_size: 0.10,
            unified_paint_flags: BRUSH_USE_UNIFIED_PAINT_SIZE
                | BRUSH_USE_UNIFIED_PAINT_COLOR,
            curve_distance_falloff_preset: CurvePreset::Custom,
            curve_distance_falloff: None, automasking_cavity_curve: None,
            curve_rand_hue: None, curve_rand_saturation: None,
            curve_rand_value: None, curve_size: None, curve_strength: None,
            curve_jitter: None, curve_hardness: None, curve_auto_smooth: None,
            curve_spacing: None, curve_plane_offset: None,
            curve_area_radius: None, curve_flow: None, curve_wet_mix: None,
            curve_wet_persistence: None, curve_density: None,
            color_jitter_flag: 0, hsv_jitter: [0.0;3],
            mask_pressure: MaskPressure::None,
            sculpt_brush_type: SculptBrushType::Draw,
            cloth_deform_grab: false, stroke_method: StrokeMethod::Space,
            image_brush_type: ImageBrushType::Draw,
            gpencil_settings: None, curves_sculpt_settings: None,
            mesh_automasking_settings: None, gradient: None,
        }
    }
}
impl Brush {
    /// `brush_init_data`: fake user + default pressure curves.
    pub fn init_data(name: &str) -> Self {
        let mut b = Self { name: name.into(), ..Default::default() };
        let d = || Some(CurveMapping::identity());
        b.curve_rand_hue = d(); b.curve_rand_saturation = d();
        b.curve_rand_value = d(); b.curve_size = d(); b.curve_strength = d();
        b.curve_jitter = d(); b.curve_hardness = d();
        b.curve_auto_smooth = Some(CurveMapping::inverted());
        b.curve_spacing = d(); b.curve_plane_offset = d();
        b.curve_area_radius = d(); b.curve_flow = d(); b.curve_wet_mix = d();
        b.curve_wet_persistence = d(); b.curve_density = d();
        b
    }
    pub fn tag_unsaved_changes(&mut self) {
        if self.linked { self.has_unsaved_changes = true; }
    }
    /// IDs referenced (`brush_foreach_id`): paint curve, gpencil
    /// materials, texture ids are represented by presence flags here.
    pub fn foreach_id(&self) -> Vec<u64> {
        let mut v = Vec::new();
        if let Some(id) = self.paint_curve { v.push(id); }
        if let Some(g) = &self.gpencil_settings {
            if let Some(m) = g.material { v.push(m); }
            if let Some(m) = g.material_alt { v.push(m); }
        }
        v
    }
    pub fn foreach_working_space_color(&mut self, mut f: impl FnMut(&mut [f32;3])) {
        f(&mut self.color); f(&mut self.secondary_color);
        if let Some(grad) = &mut self.gradient {
            for (_, rgba) in grad.iter_mut() {
                let mut rgb = [rgba[0],rgba[1],rgba[2]];
                f(&mut rgb);
                rgba[0]=rgb[0]; rgba[1]=rgb[1]; rgba[2]=rgb[2];
            }
        }
        self.color_sync_legacy();
    }
    pub fn color_sync_legacy(&mut self) {
        self.rgb = linear_to_srgb(self.color);
        self.secondary_rgb = linear_to_srgb(self.secondary_color);
    }
    /// After-liblink: unpinned gpencil material cleared; pinned flag
    /// dropped if material missing.
    pub fn blend_read_after_liblink(&mut self) {
        if let Some(g) = &mut self.gpencil_settings {
            if g.material_pinned {
                if g.material.is_none() { g.material_pinned = false; }
            } else {
                g.material = None;
            }
        }
        self.has_unsaved_changes = false;
    }
}
pub fn linear_to_srgb(c: [f32;3]) -> [f32;3] {
    c.map(|v| if v <= 0.0031308 { v*12.92 }
              else { 1.055*v.powf(1.0/2.4) - 0.055 })
}

/// `BKE_brush_add`: mode-dependent sub-settings.
pub fn bke_brush_add(name: &str, ob_mode: u32) -> Brush {
    let mut brush = Brush::init_data(name);
    brush.ob_mode = ob_mode;
    if ob_mode & OB_MODE_SCULPT_CURVES != 0 { init_curves_sculpt_settings(&mut brush); }
    if ob_mode & (OB_MODE_PAINT_GREASE_PENCIL | OB_MODE_SCULPT_GREASE_PENCIL
        | OB_MODE_WEIGHT_GREASE_PENCIL | OB_MODE_VERTEX_GREASE_PENCIL) != 0 {
        init_gpencil_settings(&mut brush);
    }
    if ob_mode & (OB_MODE_SCULPT | OB_MODE_WEIGHT_PAINT | OB_MODE_VERTEX_PAINT
        | OB_MODE_TEXTURE_PAINT) != 0 {
        init_mesh_automasking_settings(&mut brush);
    }
    brush
}
pub fn init_gpencil_settings(brush: &mut Brush) {
    let g = brush.gpencil_settings.get_or_insert(GpencilSettings {
        draw_smoothlvl:0, flag:0, draw_strength:0.0, draw_jitter:0.0,
        material:None, material_alt:None, material_pinned:false,
        curves: vec![None;9] });
    g.draw_smoothlvl = 1;
    g.flag = GP_BRUSH_USE_PRESSURE | GP_BRUSH_USE_JITTER_PRESSURE;
    g.draw_strength = 1.0;
    g.draw_jitter = 0.0;
    for c in g.curves.iter_mut() { *c = Some(CurveMapping::identity()); }
}
pub fn init_mesh_automasking_settings(brush: &mut Brush) {
    if brush.mesh_automasking_settings.is_none() {
        brush.mesh_automasking_settings = Some(MeshAutomaskingSettings {
            cavity_curve: Some(CurveMapping::identity()) });
    }
}
pub fn init_curves_sculpt_settings(brush: &mut Brush) {
    let s = brush.curves_sculpt_settings.get_or_insert(CurvesSculptSettings {
        flag:0, add_amount:0, points_per_curve:0, minimum_length:0.0,
        curve_length:0.0, curve_radius:0.0, density_add_attempts:0,
        curve_parameter_falloff:None });
    s.flag = 1; // INTERPOLATE_RADIUS
    s.add_amount = 1;
    s.points_per_curve = 8;
    s.minimum_length = 0.01;
    s.curve_length = 0.3;
    s.curve_radius = 0.01;
    s.density_add_attempts = 100;
    s.curve_parameter_falloff = Some(CurveMapping::identity());
}
/// Indirect (linked, non-local) brushes cannot be deleted.
pub fn bke_brush_delete(indirect: bool) -> bool { !indirect }

pub fn bke_brush_curve_preset(brush: &mut Brush, preset: CurvePreset) {
    let cumap = brush.curve_distance_falloff
        .get_or_insert_with(CurveMapping::identity);
    cumap.reset_preset(preset);
    brush.curve_distance_falloff_preset = preset;
    brush.tag_unsaved_changes();
}
/// Sculpt swaps mask/color texture roles.
pub fn mask_texture_get(brush: &Brush, mode: PaintMode) -> &MTex {
    if mode == PaintMode::Sculpt { &brush.mtex } else { &brush.mask_mtex }
}
pub fn color_texture_get(brush: &Brush, mode: PaintMode) -> &MTex {
    if mode == PaintMode::Sculpt { &brush.mask_mtex } else { &brush.mtex }
}

// ---------- Unified paint settings ----------
#[derive(Clone, Debug)]
pub struct UnifiedPaintSettings {
    pub size: i32, pub unprojected_size: f32, pub alpha: f32,
    pub weight: f32, pub input_samples: i32,
    pub color: [f32;3], pub secondary_color: [f32;3],
    pub rgb: [f32;3], pub secondary_rgb: [f32;3],
    pub flag: u32, pub color_jitter_flag: u32, pub hsv_jitter: [f32;3],
}
impl Default for UnifiedPaintSettings {
    fn default() -> Self { Self { size:70, unprojected_size:0.1, alpha:1.0,
        weight:1.0, input_samples:1, color:[1.0;3], secondary_color:[0.0;3],
        rgb:[1.0;3], secondary_rgb:[0.0;3], flag:0, color_jitter_flag:0,
        hsv_jitter:[0.0;3] } }
}
#[derive(Clone, Debug, Default)]
pub struct Paint {
    pub unified: UnifiedPaintSettings,
    pub pixel_radius: f32, pub start_pixel_radius: f32,
    pub tex_mouse: [f32;2], pub mask_tex_mouse: [f32;2],
    pub brush_rotation: f32, pub do_linear_conversion: bool,
}
pub fn use_unified_size(brush: Option<&Brush>) -> bool {
    brush.map_or(true, |b| b.unified_paint_flags & BRUSH_USE_UNIFIED_PAINT_SIZE != 0) }
pub fn use_unified_strength(brush: Option<&Brush>) -> bool {
    brush.map_or(true, |b| b.unified_paint_flags & BRUSH_USE_UNIFIED_PAINT_ALPHA != 0) }
pub fn use_unified_color(brush: Option<&Brush>) -> bool {
    brush.map_or(true, |b| b.unified_paint_flags & BRUSH_USE_UNIFIED_PAINT_COLOR != 0) }

pub fn color_get(paint: &Paint, brush: &Brush) -> [f32;3] {
    if use_unified_color(Some(brush)) { paint.unified.color } else { brush.color } }
pub fn secondary_color_get(paint: &Paint, brush: &Brush) -> [f32;3] {
    if use_unified_color(Some(brush)) { paint.unified.secondary_color }
    else { brush.secondary_color } }
pub fn color_set(paint: &mut Paint, brush: &mut Brush, color: [f32;3]) {
    if use_unified_color(Some(brush)) {
        paint.unified.color = color;
        paint.unified.rgb = linear_to_srgb(color);
        paint.unified.secondary_rgb = linear_to_srgb(paint.unified.secondary_color);
    } else {
        brush.color = color;
        brush.tag_unsaved_changes();
        brush.color_sync_legacy();
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorJitterSettings { pub flag: u32, pub hsv_jitter: [f32;3] }
pub fn color_jitter_get_settings(paint: &Paint, brush: &Brush)
    -> Option<ColorJitterSettings> {
    if use_unified_color(Some(brush)) {
        if paint.unified.flag & UNIFIED_PAINT_COLOR_JITTER == 0 { return None; }
        return Some(ColorJitterSettings { flag: paint.unified.color_jitter_flag,
                                         hsv_jitter: paint.unified.hsv_jitter });
    }
    if brush.flag2 & BRUSH_JITTER_COLOR == 0 { return None; }
    Some(ColorJitterSettings { flag: brush.color_jitter_flag,
                               hsv_jitter: brush.hsv_jitter })
}
pub fn size_set(paint: &mut Paint, brush: &mut Brush, size: i32) {
    let size = size.clamp(1, MAX_BRUSH_PIXEL_DIAMETER);
    if use_unified_size(Some(brush)) { paint.unified.size = size; }
    else { brush.size = size; brush.tag_unsaved_changes(); }
}
pub fn size_get(paint: &Paint, brush: &Brush) -> i32 {
    if use_unified_size(Some(brush)) { paint.unified.size } else { brush.size } }
pub fn radius_get(paint: &Paint, brush: &Brush) -> f32 {
    size_get(paint, brush) as f32 / 2.0 }
pub fn use_locked_size(paint: &Paint, brush: &Brush) -> bool {
    if brush.unified_paint_flags & BRUSH_USE_UNIFIED_PAINT_SIZE != 0 {
        paint.unified.flag & UNIFIED_PAINT_BRUSH_LOCK_SIZE != 0
    } else { brush.flag & BRUSH_LOCK_SIZE != 0 }
}
pub fn use_size_pressure(brush: &Brush) -> bool { brush.flag & BRUSH_SIZE_PRESSURE != 0 }
pub fn use_alpha_pressure(brush: &Brush) -> bool { brush.flag & BRUSH_ALPHA_PRESSURE != 0 }
pub fn unprojected_size_set(paint: &mut Paint, brush: &mut Brush, v: f32) {
    if use_unified_size(Some(brush)) { paint.unified.unprojected_size = v; }
    else { brush.unprojected_size = v; brush.tag_unsaved_changes(); }
}
pub fn unprojected_size_get(paint: &Paint, brush: &Brush) -> f32 {
    if use_unified_size(Some(brush)) { paint.unified.unprojected_size }
    else { brush.unprojected_size } }
pub fn unprojected_radius_get(paint: &Paint, brush: &Brush) -> f32 {
    unprojected_size_get(paint, brush) / 2.0 }
pub fn scale_unprojected_size(unprojected: &mut f32, new_size: i32, old_size: i32) {
    let mut scale = new_size as f32;
    if old_size != 0 { scale /= old_size as f32; }
    *unprojected *= scale;
}
pub fn scale_size(brush_size: &mut i32, new_unprojected: f32, old_unprojected: f32) {
    // Faithful to upstream, including its divide-by-new quirk
    // (scale ends up 1.0 whenever old != 0).
    let mut scale = new_unprojected;
    if old_unprojected != 0.0 { scale /= new_unprojected; }
    *brush_size = (*brush_size as f32 * scale) as i32;
}
pub fn alpha_set(paint: &mut Paint, brush: &mut Brush, alpha: f32) {
    if use_unified_strength(Some(brush)) { paint.unified.alpha = alpha; }
    else { brush.alpha = alpha; brush.tag_unsaved_changes(); }
}
pub fn alpha_get(paint: &Paint, brush: &Brush) -> f32 {
    if use_unified_strength(Some(brush)) { paint.unified.alpha } else { brush.alpha } }
pub fn weight_get(paint: &Paint, brush: &Brush) -> f32 {
    if brush.unified_paint_flags & BRUSH_USE_UNIFIED_PAINT_WEIGHT != 0 {
        paint.unified.weight } else { brush.weight } }
pub fn weight_set(paint: &mut Paint, brush: &mut Brush, v: f32) {
    if brush.unified_paint_flags & BRUSH_USE_UNIFIED_PAINT_WEIGHT != 0 {
        paint.unified.weight = v;
    } else { brush.weight = v; brush.tag_unsaved_changes(); }
}
pub fn input_samples_get(paint: &Paint, brush: &Brush) -> i32 {
    if brush.unified_paint_flags & BRUSH_USE_UNIFIED_PAINT_INPUT_SAMPLES != 0 {
        paint.unified.input_samples } else { brush.input_samples } }
pub fn input_samples_set(paint: &mut Paint, brush: &mut Brush, v: i32) {
    if brush.unified_paint_flags & BRUSH_USE_UNIFIED_PAINT_INPUT_SAMPLES != 0 {
        paint.unified.input_samples = v;
    } else { brush.input_samples = v; brush.tag_unsaved_changes(); }
}

// ---------- RNG (seeded as BKE_brush_system_init) ----------
pub struct BrushRng { state: u64 }
impl BrushRng {
    pub fn new() -> Self { Self { state: 31415682 } }
    pub fn next_float(&mut self) -> f32 {
        // xorshift64*
        let mut x = self.state;
        x ^= x >> 12; x ^= x << 25; x ^= x >> 27;
        self.state = x;
        ((x.wrapping_mul(0x2545F4914F6CDD1D) >> 40) as f32) / (1u64<<24) as f32
    }
}
impl Default for BrushRng { fn default() -> Self { Self::new() } }

pub fn jitter_pos(rng: &mut BrushRng, paint: &Paint, brush: &Brush,
                  pos: [f32;2]) -> [f32;2] {
    let rand_pos = loop {
        let r = [rng.next_float()-0.5, rng.next_float()-0.5];
        if r[0]*r[0] + r[1]*r[1] <= 0.25 { break r; }
    };
    let (diameter, spread) = if brush.flag & BRUSH_ABSOLUTE_JITTER != 0 {
        (2*brush.jitter_absolute, 1.0)
    } else {
        (2*radius_get(paint, brush) as i32, brush.jitter)
    };
    [pos[0] + 2.0*rand_pos[0]*diameter as f32*spread,
     pos[1] + 2.0*rand_pos[1]*diameter as f32*spread]
}
pub fn randomize_texture_coords(rng: &mut BrushRng, paint: &mut Paint, mask: bool) {
    let target = if mask { &mut paint.mask_tex_mouse } else { &mut paint.tex_mouse };
    target[0] = rng.next_float() * paint.pixel_radius;
    target[1] = rng.next_float() * paint.pixel_radius;
}

// ---------- Texture sampling ----------
/// Coordinate transform half of `brush_sample_tex`; `eval` stands in for
/// RE_texture_evaluate returning (intensity, rgba, has_rgb).
/// None = outside stencil.
pub fn sample_tex(paint: &Paint, brush: &Brush, mtex: &MTex, point: [f32;3],
                  stencil_pos: [f32;2], stencil_dimension: [f32;2],
                  tex_mouse: [f32;2],
                  eval: impl Fn([f32;3]) -> (f32,[f32;4],bool))
    -> Option<(f32,[f32;4],bool)> {
    match mtex.brush_map_mode {
        MapMode::ThreeD => Some(eval(point)),
        MapMode::Stencil => {
            let rotation = -mtex.stencil_angle;
            let (mut x, mut y) = (point[0]-stencil_pos[0], point[1]-stencil_pos[1]);
            if rotation.abs() > 0.001 {
                let angle = y.atan2(x) + rotation;
                let flen = (x*x+y*y).sqrt();
                x = flen*angle.cos(); y = flen*angle.sin();
            }
            if x.abs() > stencil_dimension[0] || y.abs() > stencil_dimension[1] {
                return None;
            }
            Some(eval([x/stencil_dimension[0], y/stencil_dimension[1], 0.0]))
        }
        mode => {
            let mut rotation = -brush.tip_angle;
            let (mut x, mut y, invradius) = match mode {
                MapMode::View | MapMode::Random => {
                    rotation -= paint.brush_rotation;
                    (point[0]-tex_mouse[0], point[1]-tex_mouse[1],
                     1.0/paint.pixel_radius)
                }
                _ => (point[0], point[1], 1.0/paint.start_pixel_radius), // Tiled
            };
            x *= invradius; y *= invradius;
            if rotation.abs() > 0.001 {
                let angle = y.atan2(x) + rotation;
                let flen = (x*x+y*y).sqrt();
                x = flen*angle.cos(); y = flen*angle.sin();
            }
            Some(eval([x,y,0.0]))
        }
    }
}
pub fn sample_tex_3d(paint: &Paint, brush: &Brush, mtex: Option<&MTex>,
                     point: [f32;3],
                     eval: impl Fn([f32;3]) -> (f32,[f32;4],bool))
    -> (f32,[f32;4]) {
    let (mut intensity, mut rgba, has_rgb) = match mtex {
        Some(m) if m.has_texture => match sample_tex(
            paint, brush, m, point, brush.stencil_pos, brush.stencil_dimension,
            paint.tex_mouse, eval) {
            Some(r) => r,
            None => return (0.0, [0.0;4]),
        },
        _ => (1.0, [0.0;4], false),
    };
    intensity += brush.texture_sample_bias;
    if !has_rgb { rgba = [intensity, intensity, intensity, 1.0]; }
    (intensity, rgba)
}
pub fn sample_masktex(paint: &Paint, brush: &Brush, mtex: Option<&MTex>,
                      point: [f32;2], pressure: f32,
                      eval: impl Fn([f32;3]) -> (f32,[f32;4],bool)) -> f32 {
    let Some(m) = mtex.filter(|m| m.has_texture) else { return 1.0 };
    debug_assert!(m.brush_map_mode != MapMode::ThreeD);
    let Some((intensity,_,_)) = sample_tex(
        paint, brush, m, [point[0],point[1],0.0], brush.mask_stencil_pos,
        brush.mask_stencil_dimension, paint.mask_tex_mouse, eval)
        else { return 0.0 };
    let intensity = intensity.clamp(0.0, 1.0);
    match brush.mask_pressure {
        MaskPressure::Cutoff => if (1.0-intensity) < pressure { 1.0 } else { 0.0 },
        MaskPressure::Ramp => pressure + intensity*(1.0-pressure),
        MaskPressure::None => intensity,
    }
}

// ---------- Falloff curves ----------
pub fn curve_strength_preset(preset: CurvePreset, cumap: Option<&CurveMapping>,
                             distance: f32, brush_radius: f32) -> f32 {
    if distance >= brush_radius { return 0.0; }
    let p = 1.0 - distance/brush_radius;
    match preset {
        CurvePreset::Custom => cumap.map_or(p, |c| c.evaluate(1.0-p)),
        CurvePreset::Sharp => p*p,
        CurvePreset::Smooth => 3.0*p*p - 2.0*p*p*p,
        CurvePreset::Smoother => p*p*p*(p*(p*6.0-15.0)+10.0),
        CurvePreset::Root => p.sqrt(),
        CurvePreset::Lin => p,
        CurvePreset::Constant => 1.0,
        CurvePreset::Sphere => (2.0*p - p*p).sqrt(),
        CurvePreset::Pow4 => p*p*p*p,
        CurvePreset::InvSquare => p*(2.0-p),
    }
}
pub fn curve_strength(brush: &Brush, distance: f32, radius: f32) -> f32 {
    curve_strength_preset(brush.curve_distance_falloff_preset,
                          brush.curve_distance_falloff.as_ref(), distance, radius)
}
pub fn curve_strength_clamped(brush: &Brush, distance: f32, radius: f32) -> f32 {
    curve_strength(brush, distance, radius).clamp(0.0, 1.0)
}
pub fn calc_curve_factors(preset: CurvePreset, cumap: Option<&CurveMapping>,
                          distances: &[f32], brush_radius: f32,
                          factors: &mut [f32]) {
    assert_eq!(distances.len(), factors.len());
    for (i,&d) in distances.iter().enumerate() {
        if d >= brush_radius { factors[i] = 0.0; }
        else { factors[i] *= curve_strength_preset(preset, cumap, d, brush_radius); }
    }
}
/// `curves_ensure`: allocate pressure curves whose option is enabled.
pub fn curves_ensure(brush: &mut Brush) {
    if brush.curve_distance_falloff.is_none() {
        let unsaved = brush.has_unsaved_changes;
        bke_brush_curve_preset(brush, CurvePreset::Smooth);
        brush.has_unsaved_changes = unsaved;
    }
    fn ensure(slot: &mut Option<CurveMapping>, enabled: bool, inverted: bool) {
        if enabled && slot.is_none() {
            *slot = Some(if inverted { CurveMapping::inverted() }
                         else { CurveMapping::identity() });
        }
    }
    ensure(&mut brush.curve_size, brush.flag & BRUSH_SIZE_PRESSURE != 0, false);
    ensure(&mut brush.curve_strength, brush.flag & BRUSH_ALPHA_PRESSURE != 0, false);
    ensure(&mut brush.curve_jitter, brush.flag & BRUSH_JITTER_PRESSURE != 0, false);
    ensure(&mut brush.curve_hardness, brush.flag & BRUSH_HARDNESS_PRESSURE != 0, false);
    ensure(&mut brush.curve_auto_smooth, brush.flag & BRUSH_SMOOTH_PRESSURE != 0, true);
    ensure(&mut brush.curve_spacing, brush.flag & BRUSH_SPACING_PRESSURE != 0, false);
    ensure(&mut brush.curve_plane_offset, brush.flag & BRUSH_OFFSET_PRESSURE != 0, false);
    ensure(&mut brush.curve_area_radius, brush.flag2 & BRUSH_AREA_RADIUS_PRESSURE != 0, false);
    ensure(&mut brush.curve_flow, brush.paint_flags & BRUSH_PAINT_FLOW_PRESSURE != 0, false);
    ensure(&mut brush.curve_wet_mix, brush.paint_flags & BRUSH_PAINT_WET_MIX_PRESSURE != 0, false);
    ensure(&mut brush.curve_wet_persistence,
           brush.paint_flags & BRUSH_PAINT_WET_PERSISTENCE_PRESSURE != 0, false);
    ensure(&mut brush.curve_density, brush.paint_flags & BRUSH_PAINT_DENSITY_PRESSURE != 0, false);
}
/// Radial control image (512x512 float data, row-major).
pub fn gen_radial_control(brush: &Brush, secondary: bool, display_gradient: bool,
                          eval: impl Fn([f32;3]) -> f32) -> Vec<f32> {
    let side = 512usize; let half = side/2;
    let mtex = if secondary { &brush.mask_mtex } else { &brush.mtex };
    let have_texture = mtex.has_texture;
    let mut data = vec![0.0f32; side*side];
    if have_texture {
        let step = 2.0/side as f32;
        for iy in 0..side { for ix in 0..side {
            data[iy*side+ix] = eval([-1.0+ix as f32*step, -1.0+iy as f32*step, 0.0]);
        } }
    }
    if display_gradient || have_texture {
        for i in 0..side { for j in 0..side {
            let magn = ((i as f32-half as f32).powi(2)
                        + (j as f32-half as f32).powi(2)).sqrt();
            let strength = curve_strength_clamped(brush, magn, half as f32);
            data[i*side+j] = if have_texture { data[i*side+j]*strength }
                             else { strength };
        } }
    }
    data
}
pub fn has_cube_tip(brush: &Brush, mode: PaintMode) -> bool {
    if mode != PaintMode::Sculpt { return false; }
    if brush.sculpt_brush_type == SculptBrushType::MultiplaneScrape { return true; }
    supports_tip_roundness(brush)
        && (brush.tip_roundness < 1.0 || brush.tip_scale_x != 1.0)
}

// ---------- Capabilities ----------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SculptBrushType {
    Draw, DrawSharp, Clay, ClayStrips, ClayThumb, Smooth, Layer, Inflate,
    Blob, Crease, Plane, Pinch, Mask, SceneProject, Grab, SnakeHook,
    ElasticDeform, Pose, Boundary, Thumb, Rotate, Cloth, DrawFaceSets,
    Simplify, DisplacementSmear, DisplacementEraser, SlideRelax,
    MultiplaneScrape, Paint, Smear, Blur, Nudge,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageBrushType { Draw, Mask, Smear, Clone, Fill, Soften }
use SculptBrushType as S;
fn is_paint_tool(b: &Brush) -> bool {
    matches!(b.sculpt_brush_type, S::Paint | S::Smear | S::Blur) }
fn is_grab_tool(b: &Brush) -> bool {
    (b.sculpt_brush_type == S::Cloth && b.cloth_deform_grab)
        || matches!(b.sculpt_brush_type, S::Grab | S::SnakeHook
            | S::ElasticDeform | S::Pose | S::Boundary | S::Thumb | S::Rotate)
}
pub fn supports_dyntopo(b: &Brush) -> bool {
    !matches!(b.sculpt_brush_type, S::Grab|S::Rotate|S::Cloth|S::Thumb|S::Layer
        |S::DisplacementEraser|S::DrawSharp|S::SlideRelax|S::ElasticDeform
        |S::Boundary|S::Pose|S::DrawFaceSets|S::Smooth|S::Mask)
        && !is_paint_tool(b)
}
pub fn supports_accumulate(b: &Brush) -> bool {
    matches!(b.sculpt_brush_type, S::Draw|S::DrawSharp|S::SlideRelax|S::Crease
        |S::Blob|S::Inflate|S::Clay|S::ClayStrips|S::ClayThumb|S::Rotate
        |S::Plane|S::SceneProject)
}
pub fn supports_topology_rake(b: &Brush) -> bool {
    !matches!(b.sculpt_brush_type, S::Grab|S::Rotate|S::Thumb|S::DrawSharp
        |S::DisplacementEraser|S::SlideRelax|S::Mask)
}
pub fn supports_auto_smooth(b: &Brush) -> bool {
    !matches!(b.sculpt_brush_type, S::Mask|S::Smooth) && !is_paint_tool(b) }
pub fn supports_normal_radius(b: &Brush) -> bool { b.sculpt_brush_type != S::Pose }
pub fn supports_tip_roundness(b: &Brush) -> bool {
    matches!(b.sculpt_brush_type, S::Blob|S::Blur|S::Clay|S::ClayStrips
        |S::Crease|S::Draw|S::DrawSharp|S::Grab|S::Inflate|S::Layer|S::Nudge
        |S::Paint|S::Pinch|S::Plane|S::SceneProject|S::SlideRelax|S::Smear
        |S::Smooth|S::Thumb)
}
pub fn supports_hardness(b: &Brush) -> bool { b.sculpt_brush_type != S::Pose }
pub fn supports_height(b: &Brush) -> bool { b.sculpt_brush_type == S::Layer }
pub fn supports_plane_height(b: &Brush) -> bool { b.sculpt_brush_type == S::Plane }
pub fn supports_plane_depth(b: &Brush) -> bool { b.sculpt_brush_type == S::Plane }
pub fn supports_jitter(b: &Brush) -> bool {
    !matches!(b.stroke_method, StrokeMethod::Anchored|StrokeMethod::DragDot)
        && !is_grab_tool(b) }
pub fn supports_normal_weight(b: &Brush) -> bool {
    matches!(b.sculpt_brush_type, S::Grab|S::SnakeHook|S::ElasticDeform) }
pub fn supports_rake(b: &Brush) -> bool { !is_grab_tool(b) }
pub fn supports_rake_factor(b: &Brush) -> bool { b.sculpt_brush_type == S::SnakeHook }
pub fn supports_persistence(b: &Brush) -> bool {
    matches!(b.sculpt_brush_type, S::Layer|S::Cloth) }
pub fn supports_pinch_factor(b: &Brush) -> bool {
    matches!(b.sculpt_brush_type, S::Blob|S::Crease|S::SnakeHook) }
pub fn supports_plane_offset(b: &Brush) -> bool {
    matches!(b.sculpt_brush_type, S::Clay|S::ClayStrips|S::ClayThumb|S::Plane) }
pub fn supports_random_texture_angle(b: &Brush) -> bool { !is_grab_tool(b) }
pub fn supports_sculpt_plane(b: &Brush) -> bool {
    !matches!(b.sculpt_brush_type, S::Mask|S::Smooth|S::Inflate|S::Pinch|S::Pose) }
pub fn supports_color(b: &Brush) -> bool { b.sculpt_brush_type == S::Paint }
pub fn supports_secondary_cursor_color(b: &Brush) -> bool {
    matches!(b.sculpt_brush_type, S::Blob|S::Draw|S::DrawSharp|S::Inflate
        |S::Clay|S::ClayStrips|S::ClayThumb|S::Pinch|S::Crease|S::Layer|S::Mask)
}
pub fn supports_smooth_stroke(b: &Brush) -> bool {
    !matches!(b.stroke_method, StrokeMethod::Anchored|StrokeMethod::DragDot
        |StrokeMethod::Line|StrokeMethod::Curve) && !is_grab_tool(b) }
pub fn supports_space_attenuation(b: &Brush) -> bool {
    matches!(b.stroke_method, StrokeMethod::Space|StrokeMethod::Line
        |StrokeMethod::Curve) && !is_grab_tool(b) }
pub fn supports_strength_pressure(b: &Brush) -> bool { !is_grab_tool(b) }
pub fn supports_size_pressure(b: &Brush) -> bool { !is_grab_tool(b) }
pub fn supports_auto_smooth_pressure(b: &Brush) -> bool { !is_grab_tool(b) }
pub fn supports_hardness_pressure(b: &Brush) -> bool { !is_grab_tool(b) }
pub fn supports_inverted_direction(b: &Brush) -> bool {
    matches!(b.sculpt_brush_type, S::Draw|S::DrawSharp|S::Clay|S::ClayStrips
        |S::ClayThumb|S::Smooth|S::Layer|S::Inflate|S::Blob|S::Crease|S::Plane
        |S::Pinch|S::Mask|S::SceneProject)
}
pub fn supports_gravity(b: &Brush) -> bool {
    !matches!(b.sculpt_brush_type, S::Mask|S::DrawFaceSets|S::Boundary
        |S::Smooth|S::Simplify|S::DisplacementSmear|S::DisplacementEraser)
        && !is_paint_tool(b)
}
pub fn supports_tilt(b: &Brush) -> bool {
    matches!(b.sculpt_brush_type, S::Draw|S::DrawSharp|S::Plane|S::ClayStrips) }
pub fn normal_weight_get(b: &Brush, invert: bool) -> f32 {
    if !invert { b.normal_weight }
    else if b.normal_weight == 0.0 { 1.0 } else { 0.0 }
}
pub fn implements_3d_texture_paint(b: &Brush) -> bool {
    matches!(b.image_brush_type,
             ImageBrushType::Draw|ImageBrushType::Mask|ImageBrushType::Smear) }
pub fn tip_rotation_get(paint: &Paint, b: &Brush) -> f32 {
    b.tip_angle + if supports_rake(b) { paint.brush_rotation } else { 0.0 } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_modes() {
        let b = bke_brush_add("b", OB_MODE_SCULPT);
        assert_eq!(b.size, 70); assert!(b.fake_user);
        assert!(b.mesh_automasking_settings.is_some());
        assert!(b.gpencil_settings.is_none());
        let g = bke_brush_add("g", OB_MODE_PAINT_GREASE_PENCIL);
        let gs = g.gpencil_settings.unwrap();
        assert_eq!(gs.draw_smoothlvl, 1);
        assert!(gs.flag & GP_BRUSH_USE_PRESSURE != 0);
        let c = bke_brush_add("c", OB_MODE_SCULPT_CURVES);
        let cs = c.curves_sculpt_settings.unwrap();
        assert_eq!(cs.density_add_attempts, 100);
        assert_eq!(cs.points_per_curve, 8);
    }
    #[test]
    fn falloff_presets() {
        assert_eq!(curve_strength_preset(CurvePreset::Lin, None, 0.0, 1.0), 1.0);
        assert_eq!(curve_strength_preset(CurvePreset::Lin, None, 1.0, 1.0), 0.0);
        assert!((curve_strength_preset(CurvePreset::Smooth, None, 0.5, 1.0)-0.5).abs()<1e-6);
        assert!((curve_strength_preset(CurvePreset::Sharp, None, 0.5, 1.0)-0.25).abs()<1e-6);
        let mut factors = vec![1.0, 1.0];
        calc_curve_factors(CurvePreset::Constant, None, &[0.5, 2.0], 1.0, &mut factors);
        assert_eq!(factors, vec![1.0, 0.0]);
    }
    #[test]
    fn unified_accessors() {
        let mut paint = Paint::default();
        let mut brush = Brush::init_data("b");
        size_set(&mut paint, &mut brush, 100_000);
        assert_eq!(size_get(&paint,&brush), MAX_BRUSH_PIXEL_DIAMETER);
        assert_eq!(brush.size, 70); // unified, brush untouched
        brush.unified_paint_flags = 0;
        alpha_set(&mut paint, &mut brush, 0.5);
        assert_eq!(alpha_get(&paint,&brush), 0.5);
        let mut unproj = 0.1;
        scale_unprojected_size(&mut unproj, 140, 70);
        assert!((unproj-0.2).abs() < 1e-6);
    }
    #[test]
    fn mask_pressure_and_stencil() {
        let mut paint = Paint::default(); paint.pixel_radius = 10.0;
        let mut brush = Brush::init_data("b");
        brush.mask_mtex.has_texture = true;
        brush.mask_pressure = MaskPressure::Ramp;
        let v = sample_masktex(&paint,&brush,Some(&brush.mask_mtex.clone()),
                               [0.0,0.0], 0.5, |_| (0.0,[0.0;4],false));
        assert!((v-0.5).abs() < 1e-6);
        brush.mask_mtex.brush_map_mode = MapMode::Stencil;
        brush.mask_stencil_dimension = [1.0,1.0];
        let v = sample_masktex(&paint,&brush,Some(&brush.mask_mtex.clone()),
                               [5.0,0.0], 0.5, |_| (1.0,[0.0;4],false));
        assert_eq!(v, 0.0); // outside stencil
    }
    #[test]
    fn capabilities() {
        let mut b = Brush::init_data("b");
        assert!(supports_dyntopo(&b) && supports_tilt(&b));
        b.sculpt_brush_type = S::Grab;
        assert!(!supports_dyntopo(&b) && !supports_jitter(&b)
                && supports_normal_weight(&b));
        b.sculpt_brush_type = S::Paint;
        assert!(supports_color(&b) && !supports_gravity(&b));
    }
    #[test]
    fn radial_control_centre() {
        let mut b = Brush::init_data("b");
        bke_brush_curve_preset(&mut b, CurvePreset::Lin);
        let data = gen_radial_control(&b, false, true, |_| 0.0);
        assert_eq!(data.len(), 512*512);
        assert!(data[256*512+256] > 0.99);
        assert_eq!(data[0], 0.0);
    }
}
