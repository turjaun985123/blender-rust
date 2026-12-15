//! Paint system core: palettes, paint curves, per-mode paint settings,
//! brush selection (including essentials-library defaults), overlay
//! invalidation, stroke tracking, colour jitter, rake rotation and the
//! sculpt-session bookkeeping that does not need the depsgraph/PBVH.
//!
//! Neighbour types (Brush, ToolSettings, Object, CurveMapping, asset
//! references) are duplicated in minimal form. Brushes are identified by
//! name + mode mask instead of ID pointers.

use std::sync::Arc;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/paint.cc";
pub const ORIGINAL_LINES: u32 = 2853;
pub const STATUS: &str = "written-partial: depsgraph/PBVH/BMesh/subdiv-CCG sculpt-session \
    update and pbvh construction omitted (decision logic kept as pure functions); asset \
    library import represented by reference resolution against a brush registry; GPU overlay \
    textures as snapshot state; blend write/read and ID type registration omitted; Perlin \
    noise approximated by value noise; CurveMapping reduced to preset point sets";

// Object modes verified against DNA_object_enums.h.
pub const OB_MODE_OBJECT: u16 = 0;
pub const OB_MODE_EDIT: u16 = 1 << 0;
pub const OB_MODE_SCULPT: u16 = 1 << 1;
pub const OB_MODE_VERTEX_PAINT: u16 = 1 << 2;
pub const OB_MODE_WEIGHT_PAINT: u16 = 1 << 3;
pub const OB_MODE_TEXTURE_PAINT: u16 = 1 << 4;
pub const OB_MODE_PAINT_GREASE_PENCIL: u16 = 1 << 8;
pub const OB_MODE_SCULPT_GREASE_PENCIL: u16 = 1 << 9;
pub const OB_MODE_WEIGHT_GREASE_PENCIL: u16 = 1 << 10;
pub const OB_MODE_VERTEX_GREASE_PENCIL: u16 = 1 << 11;
pub const OB_MODE_SCULPT_CURVES: u16 = 1 << 12;
// Object types (DNA_object_types.h), mesh edit flags (DNA_mesh_types.h).
pub const OB_MESH: i32 = 1;
pub const OB_GREASE_PENCIL: i32 = 30;
pub const ME_EDIT_PAINT_FACE_SEL: i32 = 1 << 3;
pub const ME_EDIT_PAINT_VERT_SEL: i32 = 1 << 5;
// Brush flags (DNA_brush_enums.h) and paint flags (DNA_scene_types.h).
pub const BRUSH_TIP_RAKE: i32 = 1 << 0;
pub const BRUSH_OVERLAY_CURSOR_OVERRIDE_ON_STROKE: i32 = 1 << 3;
pub const BRUSH_OVERLAY_PRIMARY_OVERRIDE_ON_STROKE: i32 = 1 << 4;
pub const BRUSH_OVERLAY_SECONDARY_OVERRIDE_ON_STROKE: i32 = 1 << 5;
pub const BRUSH_OVERLAY_OVERRIDE_MASK: i32 = BRUSH_OVERLAY_CURSOR_OVERRIDE_ON_STROKE
    | BRUSH_OVERLAY_PRIMARY_OVERRIDE_ON_STROKE
    | BRUSH_OVERLAY_SECONDARY_OVERRIDE_ON_STROKE;
pub const BRUSH_COLOR_JITTER_USE_HUE_AT_STROKE: i32 = 1 << 0;
pub const BRUSH_COLOR_JITTER_USE_SAT_AT_STROKE: i32 = 1 << 1;
pub const BRUSH_COLOR_JITTER_USE_VAL_AT_STROKE: i32 = 1 << 2;
pub const BRUSH_COLOR_JITTER_USE_HUE_RAND_PRESS: i32 = 1 << 3;
pub const BRUSH_COLOR_JITTER_USE_SAT_RAND_PRESS: i32 = 1 << 4;
pub const BRUSH_COLOR_JITTER_USE_VAL_RAND_PRESS: i32 = 1 << 5;
pub const PAINT_SHOW_BRUSH: i32 = 1 << 0;
pub const CURVE_PRESET_LINE: i32 = 0; // DNA_color_types.h
pub const SCULPT_ONLY_DEFORM: i32 = 1 << 8; // DNA_scene_types.h
/// Sculpt clay-strips brush type (DNA_brush_enums.h), rake spacing special case.
pub const SCULPT_BRUSH_TYPE_CLAY_STRIPS: i32 = 18;

/// Paint modes (values from BKE_paint_types.hh).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum PaintMode {
    Sculpt = 0,
    Vertex = 1,
    Weight = 2,
    Texture3D = 3,
    Texture2D = 4,
    GPencil = 6,
    VertexGPencil = 7,
    SculptGPencil = 8,
    WeightGPencil = 9,
    SculptCurves = 10,
    Invalid = 11,
}

/// Essentials brush library category (values from BKE_paint_types.hh).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i8)]
pub enum AssetCategory {
    #[default]
    Invalid = 0,
    CurvesSculpt = 1,
    GPencilDraw = 2,
    GPencilSculpt = 3,
    GPencilVertex = 4,
    GPencilWeight = 5,
    MeshSculpt = 6,
    MeshTexture = 7,
    MeshVertex = 8,
    MeshWeight = 9,
}

/// Overlay invalidation/override flags (BKE_paint_types.hh).
pub mod overlay {
    pub const INVALID_TEXTURE_PRIMARY: u8 = 1;
    pub const INVALID_TEXTURE_SECONDARY: u8 = 1 << 2;
    pub const INVALID_CURVE: u8 = 1 << 3;
    pub const INVALID_MASK: u8 =
        INVALID_TEXTURE_PRIMARY | INVALID_TEXTURE_SECONDARY | INVALID_CURVE;
    pub const OVERRIDE_CURSOR: u8 = 1 << 4;
    pub const OVERRIDE_PRIMARY: u8 = 1 << 5;
    pub const OVERRIDE_SECONDARY: u8 = 1 << 6;
    pub const OVERRIDE_MASK: u8 = OVERRIDE_CURSOR | OVERRIDE_PRIMARY | OVERRIDE_SECONDARY;
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AssetWeakReference {
    pub asset_library_type: i32,
    pub asset_library_identifier: Option<String>,
    pub relative_asset_identifier: Option<String>,
}

/// Simplified curve mapping: preset id plus control points, linear eval.
#[derive(Clone, Debug)]
pub struct CurveMapping {
    pub preset: i32,
    pub extend_extrapolate: bool,
    pub points: Vec<(f32, f32)>,
}
impl CurveMapping {
    pub fn new(preset: i32) -> Self {
        let mut cm = Self {
            preset,
            extend_extrapolate: false,
            points: Vec::new(),
        };
        cm.reset(preset);
        cm
    }
    pub fn reset(&mut self, preset: i32) {
        self.preset = preset;
        // Preset shapes reduced to representative point sets.
        self.points = match preset {
            1 => vec![(0.0, 0.0), (0.5, 0.25), (1.0, 1.0)], // sharp-ish
            2 => vec![(0.0, 0.0), (0.5, 0.75), (1.0, 1.0)], // smooth-ish
            3 => vec![(0.0, 1.0), (1.0, 0.0)],              // inverted line
            _ => vec![(0.0, 0.0), (1.0, 1.0)],              // line
        };
    }
    pub fn evaluate(&self, x: f32) -> f32 {
        if self.points.is_empty() {
            return x;
        }
        let x = if self.extend_extrapolate {
            x
        } else {
            x.clamp(0.0, 1.0)
        };
        for w in self.points.windows(2) {
            let (x0, y0) = w[0];
            let (x1, y1) = w[1];
            if x <= x1 || x1 == self.points.last().unwrap().0 {
                if (x1 - x0).abs() < f32::EPSILON {
                    return y1;
                }
                return y0 + (y1 - y0) * (x - x0) / (x1 - x0);
            }
        }
        self.points.last().unwrap().1
    }
}

/// Default randomisation curve (identity).
pub fn paint_default_curve() -> CurveMapping {
    CurveMapping::new(CURVE_PRESET_LINE)
}
/// Default cavity curve.
pub fn sculpt_default_cavity_curve() -> CurveMapping {
    CurveMapping::new(CURVE_PRESET_LINE)
}

// --- Palette ---

#[derive(Clone, Copy, Debug, Default)]
pub struct PaletteColor {
    /// Working-space (linear) colour.
    pub color: [f32; 3],
    /// Legacy sRGB mirror, kept in sync.
    pub rgb: [f32; 3],
}

fn linear_to_srgb(c: f32) -> f32 {
    if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

pub fn palette_color_sync_legacy(color: &mut PaletteColor) {
    color.rgb = color.color.map(linear_to_srgb);
}
pub fn palette_color_set(color: &mut PaletteColor, rgb: [f32; 3]) {
    color.color = rgb;
    palette_color_sync_legacy(color);
}

#[derive(Clone, Debug, Default)]
pub struct Palette {
    pub name: String,
    pub fake_user: bool,
    pub colors: Vec<PaletteColor>,
    pub active_color: i32,
}
impl Palette {
    /// New palette: fake user enabled by default.
    pub fn new(name: &str) -> Self {
        Self {
            name: name.into(),
            fake_user: true,
            ..Default::default()
        }
    }
    pub fn color_add(&mut self) -> usize {
        self.colors.push(PaletteColor::default());
        self.colors.len() - 1
    }
    pub fn color_remove(&mut self, index: usize) {
        if index >= self.colors.len() {
            return;
        }
        // Removing at/before the active colour shifts it back.
        if (self.colors.len() as i32) <= self.active_color + 1
            || index as i32 <= self.active_color
        {
            // Upstream only decrements when active is the last element;
            // keep the active index valid in all cases here.
            if self.active_color > 0 && index as i32 <= self.active_color {
                self.active_color -= 1;
            }
        }
        self.colors.remove(index);
        if self.active_color < 0 && !self.colors.is_empty() {
            self.active_color = 0;
        }
    }
    pub fn clear(&mut self) {
        self.colors.clear();
        self.active_color = 0;
    }
    /// Visit each working-space colour, re-syncing the legacy mirror after.
    pub fn foreach_working_space_color(&mut self, mut f: impl FnMut(&mut [f32; 3])) {
        for color in &mut self.colors {
            f(&mut color.color);
            palette_color_sync_legacy(color);
        }
    }
}

// --- Paint curve ---

#[derive(Clone, Copy, Debug, Default)]
pub struct PaintCurvePoint {
    pub bezier: [[f32; 3]; 3],
    pub pressure: f32,
}

#[derive(Clone, Debug, Default)]
pub struct PaintCurve {
    pub name: String,
    pub points: Vec<PaintCurvePoint>,
    pub add_index: i32,
}
impl PaintCurve {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.into(),
            ..Default::default()
        }
    }
    pub fn free_data(&mut self) {
        self.points.clear();
    }
    pub fn clamp_endpoint_add_index(&mut self, add_index: i32) {
        self.add_index = if add_index != 0 || self.points.len() == 1 {
            add_index + 1
        } else {
            0
        };
    }
}

// --- Brush / Paint ---

/// Minimal brush: identity, usable modes and per-mode brush types.
#[derive(Clone, Debug, Default)]
pub struct Brush {
    pub name: String,
    pub ob_mode: u16,
    pub image_brush_type: i32,
    pub sculpt_brush_type: i32,
    pub vertex_brush_type: i32,
    pub weight_brush_type: i32,
    pub gpencil_brush_type: i32,
    pub gpencil_vertex_brush_type: i32,
    pub gpencil_sculpt_brush_type: i32,
    pub gpencil_weight_brush_type: i32,
    pub curves_sculpt_brush_type: i32,
    /// Texture identities for overlay invalidation (0 = none).
    pub primary_tex: u64,
    pub mask_tex: u64,
    pub curve_distance_falloff: u64,
    pub tip_flags: i32,
    pub has_cube_tip: bool,
    pub supports_rake: bool,
    pub implements_3d_texture_paint: bool,
    /// Asset reference this brush was imported from, if any.
    pub asset_reference: Option<AssetWeakReference>,
}

#[derive(Clone, Debug)]
pub struct UnifiedPaintSettings {
    pub size: i32,
    pub input_samples: i32,
    pub unprojected_size: f32,
    pub alpha: f32,
    pub weight: f32,
    pub flag: i32,
    pub color: [f32; 3],
    pub secondary_color: [f32; 3],
    pub curve_rand_hue: Option<CurveMapping>,
    pub curve_rand_saturation: Option<CurveMapping>,
    pub curve_rand_value: Option<CurveMapping>,
}
impl Default for UnifiedPaintSettings {
    fn default() -> Self {
        Self {
            size: 100,
            input_samples: 1,
            unprojected_size: 0.58,
            alpha: 0.5,
            weight: 0.5,
            flag: 0,
            color: [0.0; 3],
            secondary_color: [1.0; 3],
            curve_rand_hue: None,
            curve_rand_saturation: None,
            curve_rand_value: None,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct MeshAutomaskingSettings {
    pub cavity_curve: Option<CurveMapping>,
    pub cavity_curve_op: Option<CurveMapping>,
}

#[derive(Clone, Debug, Default)]
pub struct NamedBrushAssetReference {
    pub name: String,
    pub brush_asset_reference: Option<AssetWeakReference>,
}

#[derive(Clone, Debug, Default)]
pub struct ToolSystemBrushBindings {
    pub main_brush_asset_reference: Option<AssetWeakReference>,
    pub active_brush_per_brush_type: Vec<NamedBrushAssetReference>,
}

/// Runtime half of Paint (see paint_runtime_cc for the full type).
#[derive(Clone, Debug, Default)]
pub struct PaintRuntime {
    pub initialized: bool,
    pub ob_mode: u16,
    pub asset_category: AssetCategory,
    pub previous_active_brush_reference: Option<AssetWeakReference>,
    pub last_rake: [f32; 2],
    pub last_rake_angle: f32,
    pub last_stroke_valid: bool,
    pub average_stroke_accum: [f32; 3],
    pub average_stroke_counter: i32,
    pub brush_rotation: f32,
    pub overlay_flags: u8,
    pub has_snapshots: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Paint {
    pub brush: Option<Brush>,
    pub brush_asset_reference: Option<AssetWeakReference>,
    pub palette: Option<String>,
    pub palette_users: i32,
    pub flags: i32,
    pub cavity_curve: Option<CurveMapping>,
    pub unified_paint_settings: UnifiedPaintSettings,
    pub mesh_automasking_settings: Option<MeshAutomaskingSettings>,
    pub tool_brush_bindings: ToolSystemBrushBindings,
    pub runtime: PaintRuntime,
}

impl Paint {
    pub fn brush(&self) -> Option<&Brush> {
        self.brush.as_ref()
    }
    pub fn can_use_brush(&self, brush: Option<&Brush>) -> bool {
        brush.is_none_or(|b| self.runtime.ob_mode & b.ob_mode != 0)
    }
    pub fn palette_set(&mut self, palette: Option<String>) {
        if self.palette.is_some() {
            self.palette_users -= 1;
        }
        self.palette = palette;
        if self.palette.is_some() {
            self.palette_users += 1;
        }
    }
    /// Free owned sub-data (curves, references, runtime snapshots).
    pub fn free_data(&mut self) {
        self.cavity_curve = None;
        self.brush_asset_reference = None;
        self.tool_brush_bindings = ToolSystemBrushBindings::default();
        self.unified_paint_settings.curve_rand_hue = None;
        self.unified_paint_settings.curve_rand_saturation = None;
        self.unified_paint_settings.curve_rand_value = None;
        self.mesh_automasking_settings = None;
        self.runtime = PaintRuntime::default();
    }
    /// Deep-copy owned sub-data from `src` (brush/palette stay shared names).
    pub fn copy_from(&mut self, src: &Paint, no_user_refcount: bool) {
        self.brush = src.brush.clone();
        self.cavity_curve = src.cavity_curve.clone();
        self.brush_asset_reference = src.brush_asset_reference.clone();
        self.tool_brush_bindings = src.tool_brush_bindings.clone();
        self.unified_paint_settings = src.unified_paint_settings.clone();
        if !no_user_refcount && self.palette.is_some() {
            self.palette_users += 1;
        }
        self.mesh_automasking_settings = src.mesh_automasking_settings.clone();
        self.runtime = PaintRuntime {
            asset_category: src.runtime.asset_category,
            ob_mode: src.runtime.ob_mode,
            has_snapshots: true,
            initialized: src.runtime.initialized,
            ..Default::default()
        };
    }
}

// --- Overlay invalidation ---

pub fn invalidate_overlay_all(paint: &mut Paint) {
    if paint.brush.is_some() {
        paint.runtime.overlay_flags |= overlay::INVALID_MASK;
    }
}
pub fn get_overlay_flags(paint: &Paint) -> u8 {
    paint.runtime.overlay_flags
}
pub fn reset_overlay_flag(paint: &mut Paint, flag: u8) {
    paint.runtime.overlay_flags &= !flag;
}
pub fn set_overlay_brush_override(paint: &mut Paint, flags: i32) {
    if flags & BRUSH_OVERLAY_OVERRIDE_MASK != 0 {
        if flags & BRUSH_OVERLAY_CURSOR_OVERRIDE_ON_STROKE != 0 {
            paint.runtime.overlay_flags |= overlay::OVERRIDE_CURSOR;
        }
        if flags & BRUSH_OVERLAY_PRIMARY_OVERRIDE_ON_STROKE != 0 {
            paint.runtime.overlay_flags |= overlay::OVERRIDE_PRIMARY;
        }
        if flags & BRUSH_OVERLAY_SECONDARY_OVERRIDE_ON_STROKE != 0 {
            paint.runtime.overlay_flags |= overlay::OVERRIDE_SECONDARY;
        }
    } else {
        paint.runtime.overlay_flags &= !overlay::OVERRIDE_MASK;
    }
}
pub fn cursor_reinitialize_textures(paint: &mut Paint) {
    paint.runtime.has_snapshots = true;
    invalidate_overlay_all(paint);
}

// --- Tool settings / mode dispatch ---

#[derive(Debug, Default)]
pub struct ToolSettings {
    pub sculpt: Option<Box<Paint>>,
    pub vpaint: Option<Box<Paint>>,
    pub wpaint: Option<Box<Paint>>,
    pub imapaint: Paint,
    pub gp_paint: Option<Box<Paint>>,
    pub gp_vertexpaint: Option<Box<Paint>>,
    pub gp_sculptpaint: Option<Box<Paint>>,
    pub gp_weightpaint: Option<Box<Paint>>,
    pub curves_sculpt: Option<Box<Paint>>,
}

fn mode_ob_mode(mode: PaintMode) -> (u16, AssetCategory) {
    match mode {
        PaintMode::Sculpt => (OB_MODE_SCULPT, AssetCategory::MeshSculpt),
        PaintMode::Vertex => (OB_MODE_VERTEX_PAINT, AssetCategory::MeshVertex),
        PaintMode::Weight => (OB_MODE_WEIGHT_PAINT, AssetCategory::MeshWeight),
        PaintMode::Texture2D | PaintMode::Texture3D => {
            (OB_MODE_TEXTURE_PAINT, AssetCategory::MeshTexture)
        }
        PaintMode::GPencil => (OB_MODE_PAINT_GREASE_PENCIL, AssetCategory::GPencilDraw),
        PaintMode::VertexGPencil => {
            (OB_MODE_VERTEX_GREASE_PENCIL, AssetCategory::GPencilVertex)
        }
        PaintMode::SculptGPencil => {
            (OB_MODE_SCULPT_GREASE_PENCIL, AssetCategory::GPencilSculpt)
        }
        PaintMode::WeightGPencil => {
            (OB_MODE_WEIGHT_GREASE_PENCIL, AssetCategory::GPencilWeight)
        }
        PaintMode::SculptCurves => (OB_MODE_SCULPT_CURVES, AssetCategory::CurvesSculpt),
        PaintMode::Invalid => (0, AssetCategory::Invalid),
    }
}

fn paint_init_data(paint: &mut Paint) {
    let defaults = UnifiedPaintSettings::default();
    let ups = &mut paint.unified_paint_settings;
    ups.size = defaults.size;
    ups.input_samples = defaults.input_samples;
    ups.unprojected_size = defaults.unprojected_size;
    ups.alpha = defaults.alpha;
    ups.weight = defaults.weight;
    ups.flag = defaults.flag;
    ups.color = defaults.color;
    ups.secondary_color = defaults.secondary_color;
    if ups.curve_rand_hue.is_none() {
        ups.curve_rand_hue = Some(paint_default_curve());
    }
    if ups.curve_rand_saturation.is_none() {
        ups.curve_rand_saturation = Some(paint_default_curve());
    }
    if ups.curve_rand_value.is_none() {
        ups.curve_rand_value = Some(paint_default_curve());
    }
}

pub fn paint_mesh_automasking_settings_ensure(paint: &mut Paint) {
    if paint.mesh_automasking_settings.is_none() {
        paint.mesh_automasking_settings = Some(MeshAutomaskingSettings {
            cavity_curve: Some(sculpt_default_cavity_curve()),
            cavity_curve_op: Some(sculpt_default_cavity_curve()),
        });
    }
}

fn runtime_init(paint: &mut Paint, mode: PaintMode) {
    let (ob_mode, category) = mode_ob_mode(mode);
    paint.runtime.ob_mode = ob_mode;
    paint.runtime.asset_category = category;
    paint.runtime.has_snapshots = true;
    paint.runtime.initialized = true;
}

impl ToolSettings {
    fn slot_mut(&mut self, mode: PaintMode) -> Option<&mut Option<Box<Paint>>> {
        match mode {
            PaintMode::Sculpt => Some(&mut self.sculpt),
            PaintMode::Vertex => Some(&mut self.vpaint),
            PaintMode::Weight => Some(&mut self.wpaint),
            PaintMode::GPencil => Some(&mut self.gp_paint),
            PaintMode::VertexGPencil => Some(&mut self.gp_vertexpaint),
            PaintMode::SculptGPencil => Some(&mut self.gp_sculptpaint),
            PaintMode::WeightGPencil => Some(&mut self.gp_weightpaint),
            PaintMode::SculptCurves => Some(&mut self.curves_sculpt),
            _ => None,
        }
    }

    /// Ensure paint settings exist for `mode`. True if they already did.
    pub fn paint_ensure(&mut self, mode: PaintMode) -> bool {
        match mode {
            PaintMode::Texture2D | PaintMode::Texture3D => {
                if self.imapaint.runtime.initialized {
                    return true;
                }
                paint_init_data(&mut self.imapaint);
                self.imapaint.flags |= PAINT_SHOW_BRUSH;
                runtime_init(&mut self.imapaint, mode);
                false
            }
            PaintMode::Invalid => false,
            _ => {
                let existed = self.slot_mut(mode).is_some_and(|s| s.is_some());
                if !existed {
                    let mut paint = Paint::default();
                    paint_init_data(&mut paint);
                    if matches!(
                        mode,
                        PaintMode::Sculpt | PaintMode::Vertex | PaintMode::Weight
                    ) {
                        paint_mesh_automasking_settings_ensure(&mut paint);
                    }
                    paint.flags |= PAINT_SHOW_BRUSH;
                    runtime_init(&mut paint, mode);
                    *self.slot_mut(mode).unwrap() = Some(Box::new(paint));
                } else {
                    // Re-derive runtime identity for existing settings.
                    let slot = self.slot_mut(mode).unwrap();
                    runtime_init(slot.as_mut().unwrap(), mode);
                }
                existed
            }
        }
    }

    pub fn paint_get_active_from_paintmode(&mut self, mode: PaintMode) -> Option<&mut Paint> {
        match mode {
            PaintMode::Texture2D | PaintMode::Texture3D => Some(&mut self.imapaint),
            PaintMode::Invalid => None,
            _ => self
                .slot_mut(mode)
                .and_then(|s| s.as_mut().map(|b| &mut **b)),
        }
    }

    /// Visit every existing mode's paint settings (image paint last).
    pub fn foreach_mode(&mut self, mut f: impl FnMut(&mut Paint)) {
        for slot in [
            &mut self.vpaint,
            &mut self.wpaint,
            &mut self.sculpt,
            &mut self.gp_paint,
            &mut self.gp_vertexpaint,
            &mut self.gp_sculptpaint,
            &mut self.gp_weightpaint,
            &mut self.curves_sculpt,
        ] {
            if let Some(paint) = slot {
                f(paint);
            }
        }
        f(&mut self.imapaint);
    }

    pub fn invalidate_overlay_tex(&mut self, tex: u64) {
        self.foreach_mode(|paint| {
            if let Some(brush) = &paint.brush {
                if brush.primary_tex == tex && tex != 0 {
                    paint.runtime.overlay_flags |= overlay::INVALID_TEXTURE_PRIMARY;
                }
                if brush.mask_tex == tex && tex != 0 {
                    paint.runtime.overlay_flags |= overlay::INVALID_TEXTURE_SECONDARY;
                }
            }
        });
    }
    pub fn invalidate_cursor_overlay(&mut self, curve: u64) {
        self.foreach_mode(|paint| {
            if paint
                .brush
                .as_ref()
                .is_some_and(|b| b.curve_distance_falloff == curve && curve != 0)
            {
                paint.runtime.overlay_flags |= overlay::INVALID_CURVE;
            }
        });
    }
    pub fn invalidate_overlay_all_modes(&mut self) {
        self.foreach_mode(|paint| invalidate_overlay_all(paint));
    }
}

/// Tool-enum identifier for a mode (RNA enum name upstream).
pub fn paint_tool_enum_name(mode: PaintMode) -> Option<&'static str> {
    match mode {
        PaintMode::Sculpt => Some("brush_sculpt_brush_type"),
        PaintMode::Vertex => Some("brush_vertex_brush_type"),
        PaintMode::Weight => Some("brush_weight_brush_type"),
        PaintMode::Texture2D | PaintMode::Texture3D => Some("brush_image_brush_type"),
        PaintMode::GPencil => Some("brush_gpencil_types"),
        PaintMode::VertexGPencil => Some("brush_gpencil_vertex_types"),
        PaintMode::SculptGPencil => Some("brush_gpencil_sculpt_types"),
        PaintMode::WeightGPencil => Some("brush_gpencil_weight_types"),
        PaintMode::SculptCurves => Some("brush_curves_sculpt_brush_type"),
        PaintMode::Invalid => None,
    }
}

pub fn paint_object_mode_from_paintmode(mode: PaintMode) -> u16 {
    match mode {
        PaintMode::Sculpt => OB_MODE_SCULPT,
        PaintMode::Vertex => OB_MODE_VERTEX_PAINT,
        PaintMode::Weight => OB_MODE_WEIGHT_PAINT,
        PaintMode::Texture2D | PaintMode::Texture3D => OB_MODE_TEXTURE_PAINT,
        PaintMode::SculptCurves => OB_MODE_SCULPT_CURVES,
        PaintMode::GPencil => OB_MODE_PAINT_GREASE_PENCIL,
        // Upstream maps the remaining GPencil modes to object mode too.
        _ => OB_MODE_OBJECT,
    }
}

/// Active paint mode from object mode/type and image-editor presence.
/// `image_space_mode_paint` = an image editor in paint mode is active.
pub fn paintmode_from_context(
    object_mode: Option<u16>,
    object_type: i32,
    in_image_space: bool,
    image_space_mode_paint: bool,
) -> PaintMode {
    if in_image_space {
        if object_mode == Some(OB_MODE_EDIT) {
            if image_space_mode_paint {
                return PaintMode::Texture2D;
            }
            // Falls through to object-mode dispatch upstream only when not
            // in an image space; edit mode in image space yields Texture2D
            // default below.
        } else {
            return PaintMode::Texture2D;
        }
    }
    match object_mode {
        Some(OB_MODE_SCULPT) => PaintMode::Sculpt,
        Some(OB_MODE_SCULPT_GREASE_PENCIL) => {
            if object_type == OB_GREASE_PENCIL {
                PaintMode::SculptGPencil
            } else {
                PaintMode::Invalid
            }
        }
        Some(OB_MODE_PAINT_GREASE_PENCIL) => PaintMode::GPencil,
        Some(OB_MODE_WEIGHT_GREASE_PENCIL) => PaintMode::WeightGPencil,
        Some(OB_MODE_VERTEX_GREASE_PENCIL) => PaintMode::VertexGPencil,
        Some(OB_MODE_VERTEX_PAINT) => PaintMode::Vertex,
        Some(OB_MODE_WEIGHT_PAINT) => PaintMode::Weight,
        Some(OB_MODE_TEXTURE_PAINT) => PaintMode::Texture3D,
        Some(OB_MODE_SCULPT_CURVES) => PaintMode::SculptCurves,
        _ => PaintMode::Texture2D,
    }
}

/// Space types / context modes for tool-based mode lookup (DNA_space_types
/// and context mode values are only compared, kept symbolic here).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolSpace {
    View3D,
    Image,
    Other,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolMode {
    Sculpt,
    PaintVertex,
    PaintWeight,
    PaintTexture,
    PaintGpencil,
    VertexGpencil,
    SculptGpencil,
    WeightGpencil,
    SculptCurves,
    ImagePaint,
    Other,
}
pub fn paintmode_from_tool(space: ToolSpace, mode: ToolMode) -> PaintMode {
    match (space, mode) {
        (ToolSpace::View3D, ToolMode::Sculpt) => PaintMode::Sculpt,
        (ToolSpace::View3D, ToolMode::PaintVertex) => PaintMode::Vertex,
        (ToolSpace::View3D, ToolMode::PaintWeight) => PaintMode::Weight,
        (ToolSpace::View3D, ToolMode::PaintGpencil) => PaintMode::GPencil,
        (ToolSpace::View3D, ToolMode::PaintTexture) => PaintMode::Texture3D,
        (ToolSpace::View3D, ToolMode::VertexGpencil) => PaintMode::VertexGPencil,
        (ToolSpace::View3D, ToolMode::SculptGpencil) => PaintMode::SculptGPencil,
        (ToolSpace::View3D, ToolMode::WeightGpencil) => PaintMode::WeightGPencil,
        (ToolSpace::View3D, ToolMode::SculptCurves) => PaintMode::SculptCurves,
        (ToolSpace::Image, ToolMode::ImagePaint) => PaintMode::Texture2D,
        _ => PaintMode::Invalid,
    }
}

pub fn brush_type_from_obmode(brush: &Brush, ob_mode: u16) -> Option<i32> {
    match ob_mode {
        OB_MODE_TEXTURE_PAINT | OB_MODE_EDIT => Some(brush.image_brush_type),
        OB_MODE_SCULPT => Some(brush.sculpt_brush_type),
        OB_MODE_VERTEX_PAINT => Some(brush.vertex_brush_type),
        OB_MODE_WEIGHT_PAINT => Some(brush.weight_brush_type),
        OB_MODE_PAINT_GREASE_PENCIL => Some(brush.gpencil_brush_type),
        OB_MODE_VERTEX_GREASE_PENCIL => Some(brush.gpencil_vertex_brush_type),
        OB_MODE_SCULPT_GREASE_PENCIL => Some(brush.gpencil_sculpt_brush_type),
        OB_MODE_WEIGHT_GREASE_PENCIL => Some(brush.gpencil_weight_brush_type),
        OB_MODE_SCULPT_CURVES => Some(brush.curves_sculpt_brush_type),
        _ => None,
    }
}
pub fn brush_type_from_paintmode(brush: &Brush, mode: PaintMode) -> Option<i32> {
    match mode {
        PaintMode::Texture2D | PaintMode::Texture3D => Some(brush.image_brush_type),
        PaintMode::Sculpt => Some(brush.sculpt_brush_type),
        PaintMode::Vertex => Some(brush.vertex_brush_type),
        PaintMode::Weight => Some(brush.weight_brush_type),
        PaintMode::GPencil => Some(brush.gpencil_brush_type),
        PaintMode::VertexGPencil => Some(brush.gpencil_vertex_brush_type),
        PaintMode::SculptGPencil => Some(brush.gpencil_sculpt_brush_type),
        PaintMode::WeightGPencil => Some(brush.gpencil_weight_brush_type),
        PaintMode::SculptCurves => Some(brush.curves_sculpt_brush_type),
        PaintMode::Invalid => None,
    }
}

// --- Brush asset references / essentials defaults ---

pub fn essentials_asset_file_name(category: AssetCategory) -> Option<&'static str> {
    match category {
        AssetCategory::MeshSculpt => Some("essentials_brushes-mesh_sculpt.blend"),
        AssetCategory::MeshVertex => Some("essentials_brushes-mesh_vertex.blend"),
        AssetCategory::MeshWeight => Some("essentials_brushes-mesh_weight.blend"),
        AssetCategory::MeshTexture => Some("essentials_brushes-mesh_texture.blend"),
        AssetCategory::GPencilDraw => Some("essentials_brushes-gp_draw.blend"),
        AssetCategory::GPencilSculpt => Some("essentials_brushes-gp_sculpt.blend"),
        AssetCategory::GPencilWeight => Some("essentials_brushes-gp_weight.blend"),
        AssetCategory::GPencilVertex => Some("essentials_brushes-gp_vertex.blend"),
        AssetCategory::CurvesSculpt => Some("essentials_brushes-curve_sculpt.blend"),
        AssetCategory::Invalid => None,
    }
}

/// Essentials library type value (ASSET_LIBRARY_ESSENTIALS).
pub const ASSET_LIBRARY_ESSENTIALS: i32 = 2;

pub fn brush_asset_reference_from_essentials(
    name: &str,
    category: AssetCategory,
) -> Option<AssetWeakReference> {
    let file = essentials_asset_file_name(category)?;
    Some(AssetWeakReference {
        asset_library_type: ASSET_LIBRARY_ESSENTIALS,
        asset_library_identifier: None,
        relative_asset_identifier: Some(format!("brushes/{file}/Brush/{name}")),
    })
}

/// Default essentials brush name per category and optional brush type.
/// Type values verified against DNA_brush_enums.h where named.
pub fn brush_default_essentials_name(category: AssetCategory, brush_type: Option<i32>) -> &'static str {
    match category {
        AssetCategory::MeshSculpt => match brush_type {
            Some(19) => "Mask",                    // SCULPT_BRUSH_TYPE_MASK
            Some(27) => "Face Set Paint",          // SCULPT_BRUSH_TYPE_DRAW_FACE_SETS
            Some(28) => "Paint Hard",              // SCULPT_BRUSH_TYPE_PAINT
            Some(15) => "Density",                 // SCULPT_BRUSH_TYPE_SIMPLIFY
            Some(31) => "Erase Multires Displacement",
            Some(32) => "Smear Multires Displacement",
            _ => "Draw",
        },
        AssetCategory::MeshVertex => match brush_type {
            Some(1) => "Blur",
            Some(2) => "Average",
            Some(3) => "Smear",
            _ => "Paint Hard",
        },
        AssetCategory::MeshWeight => match brush_type {
            Some(1) => "Blur",
            Some(2) => "Average",
            Some(3) => "Smear",
            _ => "Add Weight",
        },
        AssetCategory::MeshTexture => match brush_type {
            Some(1) => "Blur",  // SOFTEN
            Some(2) => "Smear",
            Some(4) => "Fill",
            Some(5) => "Mask",
            Some(3) => "Clone",
            _ => "Paint Hard",
        },
        AssetCategory::CurvesSculpt => match brush_type {
            Some(3) => "Add",
            Some(1) => "Delete",
            Some(9) => "Density",
            Some(5) => "Select",
            _ => "Comb",
        },
        AssetCategory::GPencilDraw => match brush_type {
            Some(2) => "Eraser Hard",
            Some(1) => "Fill",
            _ => "Pencil",
        },
        AssetCategory::GPencilVertex => match brush_type {
            Some(1) => "Blur",
            Some(2) => "Average",
            Some(4) => "Smear",
            Some(5) => "Replace",
            _ => "Paint",
        },
        AssetCategory::GPencilSculpt => match brush_type {
            Some(8) => "Clone",
            _ => "Pull",
        },
        AssetCategory::GPencilWeight => match brush_type {
            Some(1) => "Blur",
            Some(2) => "Average",
            Some(3) => "Smear",
            _ => "Paint",
        },
        AssetCategory::Invalid => "",
    }
}

pub fn brush_type_default_reference(
    category: AssetCategory,
    brush_type: Option<i32>,
) -> Option<AssetWeakReference> {
    let name = brush_default_essentials_name(category, brush_type);
    if name.is_empty() {
        return None;
    }
    brush_asset_reference_from_essentials(name, category)
}

fn set_essentials_reference(paint: &mut Paint, name: &str) {
    paint.brush_asset_reference =
        brush_asset_reference_from_essentials(name, paint.runtime.asset_category);
    paint.brush = None;
}

fn set_default_reference(paint: &mut Paint) {
    if !paint.runtime.initialized {
        return;
    }
    let name = brush_default_essentials_name(paint.runtime.asset_category, None);
    if !name.is_empty() {
        set_essentials_reference(paint, name);
    }
}

pub fn brushes_set_default_references(ts: &mut ToolSettings) {
    ts.foreach_mode(|paint| set_default_reference(paint));
}

/// Resolve the active brush from its asset reference against a registry of
/// available brushes (stand-in for asset-library import). Clears the
/// reference if it resolves to nothing usable.
pub fn brush_update_from_asset_reference(
    paint: &mut Paint,
    registry: &[Brush],
    locked_for_linking: bool,
) -> bool {
    if locked_for_linking || paint.brush.is_some() {
        return false;
    }
    let Some(reference) = paint.brush_asset_reference.clone() else {
        return false;
    };
    let found = registry
        .iter()
        .find(|b| b.asset_reference.as_ref() == Some(&reference));
    match found {
        Some(brush) if paint.runtime.ob_mode & brush.ob_mode != 0 => {
            paint.brush = Some(brush.clone());
            true
        }
        _ => {
            paint.brush_asset_reference = None;
            false
        }
    }
}

pub fn paint_brush_set(paint: &mut Paint, brush: Option<Brush>) -> bool {
    if !paint.can_use_brush(brush.as_ref()) {
        return false;
    }
    paint.brush_asset_reference = brush.as_ref().and_then(|b| b.asset_reference.clone());
    paint.brush = brush;
    invalidate_overlay_all(paint);
    true
}

pub fn paint_brush_set_default(paint: &mut Paint, registry: &[Brush]) -> bool {
    set_default_reference(paint);
    brush_update_from_asset_reference(paint, registry, false)
}
pub fn paint_brush_set_essentials(paint: &mut Paint, registry: &[Brush], name: &str) -> bool {
    set_essentials_reference(paint, name);
    brush_update_from_asset_reference(paint, registry, false)
}
pub fn brushes_ensure(paint: &mut Paint, registry: &[Brush]) {
    if paint.brush_asset_reference.is_some() {
        brush_update_from_asset_reference(paint, registry, false);
    }
    if paint.brush.is_none() {
        paint_brush_set_default(paint, registry);
    }
}
/// Clear a brush whose mode no longer matches, falling back to default.
pub fn brushes_validate(paint: &mut Paint, registry: &[Brush]) {
    let invalid = paint
        .brush
        .as_ref()
        .is_some_and(|b| paint.runtime.ob_mode & b.ob_mode == 0);
    if invalid {
        paint_brush_set(paint, None);
        paint_brush_set_default(paint, registry);
    }
}
pub fn previous_asset_reference_set(paint: &mut Paint, reference: AssetWeakReference) {
    paint.runtime.previous_active_brush_reference = Some(reference);
}
pub fn previous_asset_reference_clear(paint: &mut Paint) {
    paint.runtime.previous_active_brush_reference = None;
}
pub fn foreach_asset_weak_reference(
    paint: &mut Paint,
    mut f: impl FnMut(&mut AssetWeakReference),
) {
    if let Some(r) = &mut paint.brush_asset_reference {
        f(r);
    }
    if let Some(r) = &mut paint.runtime.previous_active_brush_reference {
        f(r);
    }
    if let Some(r) = &mut paint.tool_brush_bindings.main_brush_asset_reference {
        f(r);
    }
    for binding in &mut paint.tool_brush_bindings.active_brush_per_brush_type {
        if let Some(r) = &mut binding.brush_asset_reference {
            f(r);
        }
    }
}

/// Initialise a mode: ensure settings, optionally brushes, cavity curve and
/// automasking where applicable.
pub fn paint_init(ts: &mut ToolSettings, mode: PaintMode, registry: &[Brush], ensure_brushes: bool) {
    ts.paint_ensure(mode);
    if let Some(paint) = ts.paint_get_active_from_paintmode(mode) {
        if ensure_brushes {
            brushes_ensure(paint, registry);
        }
        if paint.cavity_curve.is_none() {
            paint_cavity_curve_preset(paint, CURVE_PRESET_LINE);
        }
        if matches!(
            mode,
            PaintMode::Sculpt | PaintMode::Vertex | PaintMode::Weight | PaintMode::Texture3D
        ) {
            paint_mesh_automasking_settings_ensure(paint);
        }
    }
}

pub fn paint_cavity_curve_preset(paint: &mut Paint, preset: i32) {
    let curve = paint
        .cavity_curve
        .get_or_insert_with(|| CurveMapping::new(preset));
    curve.extend_extrapolate = false;
    curve.reset(preset);
}

// --- Selection tests ---

#[derive(Clone, Copy, Debug, Default)]
pub struct ObjectInfo {
    pub object_type: i32,
    pub mode: u16,
    pub has_data: bool,
    pub mesh_editflag: i32,
}
pub fn paint_select_face_test(ob: Option<&ObjectInfo>) -> bool {
    ob.is_some_and(|o| {
        o.object_type == OB_MESH
            && o.has_data
            && o.mesh_editflag & ME_EDIT_PAINT_FACE_SEL != 0
            && o.mode & (OB_MODE_VERTEX_PAINT | OB_MODE_WEIGHT_PAINT | OB_MODE_TEXTURE_PAINT) != 0
    })
}
pub fn paint_select_vert_test(ob: Option<&ObjectInfo>) -> bool {
    ob.is_some_and(|o| {
        o.object_type == OB_MESH
            && o.has_data
            && o.mesh_editflag & ME_EDIT_PAINT_VERT_SEL != 0
            && o.mode & (OB_MODE_WEIGHT_PAINT | OB_MODE_VERTEX_PAINT) != 0
    })
}
pub fn paint_select_grease_pencil_test(ob: Option<&ObjectInfo>) -> bool {
    ob.is_some_and(|o| {
        o.has_data
            && o.object_type == OB_GREASE_PENCIL
            && o.mode
                & (OB_MODE_PAINT_GREASE_PENCIL
                    | OB_MODE_SCULPT_GREASE_PENCIL
                    | OB_MODE_VERTEX_GREASE_PENCIL)
                != 0
    })
}
pub fn paint_select_elem_test(ob: Option<&ObjectInfo>) -> bool {
    paint_select_vert_test(ob)
        || paint_select_face_test(ob)
        || paint_select_grease_pencil_test(ob)
}
pub fn paint_always_hide_test(ob: Option<&ObjectInfo>) -> bool {
    ob.is_some_and(|o| {
        o.object_type == OB_MESH
            && o.has_data
            && o.mode & (OB_MODE_WEIGHT_PAINT | OB_MODE_VERTEX_PAINT) != 0
    })
}

// --- Stroke tracking / colour jitter ---

pub fn stroke_get_average(paint: &Paint, object_location: [f32; 3]) -> [f32; 3] {
    let rt = &paint.runtime;
    if rt.last_stroke_valid && rt.average_stroke_counter > 0 {
        let fac = 1.0 / rt.average_stroke_counter as f32;
        rt.average_stroke_accum.map(|c| c * fac)
    } else {
        object_location
    }
}
pub fn stroke_track_location(paint: &mut Paint, location: [f32; 3]) {
    for i in 0..3 {
        paint.runtime.average_stroke_accum[i] += location[i];
    }
    paint.runtime.average_stroke_counter += 1;
    paint.runtime.last_stroke_valid = true;
}
pub fn stroke_set_location(paint: &mut Paint, location: [f32; 3]) {
    paint.runtime.average_stroke_accum = location;
    paint.runtime.average_stroke_counter = 1;
    paint.runtime.last_stroke_valid = true;
}

#[derive(Clone, Debug, Default)]
pub struct BrushColorJitterSettings {
    pub flag: i32,
    pub hue: f32,
    pub saturation: f32,
    pub value: f32,
    pub curve_hue_jitter: Option<CurveMapping>,
    pub curve_sat_jitter: Option<CurveMapping>,
    pub curve_val_jitter: Option<CurveMapping>,
}

fn rgb_to_hsv(rgb: [f32; 3]) -> [f32; 3] {
    let max = rgb[0].max(rgb[1]).max(rgb[2]);
    let min = rgb[0].min(rgb[1]).min(rgb[2]);
    let d = max - min;
    let h = if d == 0.0 {
        0.0
    } else if max == rgb[0] {
        ((rgb[1] - rgb[2]) / d).rem_euclid(6.0) / 6.0
    } else if max == rgb[1] {
        ((rgb[2] - rgb[0]) / d + 2.0) / 6.0
    } else {
        ((rgb[0] - rgb[1]) / d + 4.0) / 6.0
    };
    let s = if max == 0.0 { 0.0 } else { d / max };
    [h, s, max]
}
fn hsv_to_rgb(hsv: [f32; 3]) -> [f32; 3] {
    let [h, s, v] = hsv;
    let i = (h * 6.0).floor();
    let f = h * 6.0 - i;
    let p = v * (1.0 - s);
    let q = v * (1.0 - f * s);
    let t = v * (1.0 - (1.0 - f) * s);
    match (i as i32).rem_euclid(6) {
        0 => [v, t, p],
        1 => [q, v, p],
        2 => [p, v, t],
        3 => [p, q, v],
        4 => [t, p, v],
        _ => [v, p, q],
    }
}

/// Smooth value noise in [0, 1] (Perlin stand-in; see STATUS).
fn value_noise(x: f32, y: f32) -> f32 {
    let hash = |ix: i32, iy: i32| {
        let mut h = (ix as u32).wrapping_mul(0x27d4_eb2d) ^ (iy as u32).wrapping_mul(0x1656_67b1);
        h ^= h >> 15;
        h = h.wrapping_mul(0x85eb_ca6b);
        h ^= h >> 13;
        (h >> 8) as f32 / (1u32 << 24) as f32
    };
    let (ix, iy) = (x.floor() as i32, y.floor() as i32);
    let (fx, fy) = (x - x.floor(), y - y.floor());
    let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
    let (sx, sy) = (smooth(fx), smooth(fy));
    let top = hash(ix, iy) * (1.0 - sx) + hash(ix + 1, iy) * sx;
    let bottom = hash(ix, iy + 1) * (1.0 - sx) + hash(ix + 1, iy + 1) * sx;
    top * (1.0 - sy) + bottom * sy
}

/// Randomise a colour by HSV jitter along a stroke.
pub fn paint_randomize_color(
    jitter: &BrushColorJitterSettings,
    initial_hsv_jitter: [f32; 3],
    distance: f32,
    pressure: f32,
    color: [f32; 3],
) -> [f32; 3] {
    let noise_scale = 1.0 / 20.0;
    let random = |at_stroke: bool, initial: f32| {
        if at_stroke {
            initial
        } else {
            value_noise(distance * noise_scale, initial * 100.0)
        }
    };
    let random_hue = random(
        jitter.flag & BRUSH_COLOR_JITTER_USE_HUE_AT_STROKE != 0,
        initial_hsv_jitter[0],
    );
    let random_sat = random(
        jitter.flag & BRUSH_COLOR_JITTER_USE_SAT_AT_STROKE != 0,
        initial_hsv_jitter[1],
    );
    let random_val = random(
        jitter.flag & BRUSH_COLOR_JITTER_USE_VAL_AT_STROKE != 0,
        initial_hsv_jitter[2],
    );
    let scale = |base: f32, use_press: bool, curve: &Option<CurveMapping>| {
        if use_press {
            base * curve.as_ref().map_or(1.0, |c| c.evaluate(pressure))
        } else {
            base
        }
    };
    let hue_scale = scale(
        jitter.hue,
        jitter.flag & BRUSH_COLOR_JITTER_USE_HUE_RAND_PRESS != 0,
        &jitter.curve_hue_jitter,
    );
    let sat_scale = scale(
        jitter.saturation,
        jitter.flag & BRUSH_COLOR_JITTER_USE_SAT_RAND_PRESS != 0,
        &jitter.curve_sat_jitter,
    );
    let val_scale = scale(
        jitter.value,
        jitter.flag & BRUSH_COLOR_JITTER_USE_VAL_RAND_PRESS != 0,
        &jitter.curve_val_jitter,
    );
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let mut hsv = rgb_to_hsv(color);
    hsv[0] += lerp(0.5, random_hue, hue_scale) - 0.5;
    if hsv[0] > 1.0 {
        hsv[0] -= 1.0;
    } else if hsv[0] < 0.0 {
        hsv[0] += 1.0;
    }
    hsv[1] *= lerp(1.0, random_sat * 2.0, sat_scale);
    hsv[2] *= lerp(1.0, random_val * 2.0, val_scale);
    hsv_to_rgb(hsv)
}

// --- Hidden geometry / capability queries ---

/// CCG grid index for (x, y) in a grid of `grid_size` (row-major).
fn ccg_index(grid_size: usize, x: usize, y: usize) -> usize {
    y * grid_size + x
}
pub fn paint_is_grid_face_hidden(grid_hidden: &[bool], grid_size: usize, x: usize, y: usize) -> bool {
    [
        (x, y),
        (x + 1, y),
        (x + 1, y + 1),
        (x, y + 1),
    ]
    .iter()
    .any(|&(cx, cy)| grid_hidden.get(ccg_index(grid_size, cx, cy)).copied().unwrap_or(false))
}
/// BMesh face hidden if any of its verts is hidden.
pub fn paint_is_bmesh_face_hidden(vert_hidden: &[bool]) -> bool {
    vert_hidden.iter().any(|h| *h)
}

pub fn supports_scene_size(mode: PaintMode, brush: &Brush, experimental_3d_paint: bool) -> bool {
    match mode {
        PaintMode::Sculpt => true,
        PaintMode::Vertex | PaintMode::Weight => false,
        PaintMode::Texture3D => {
            experimental_3d_paint && brush.implements_3d_texture_paint
        }
        PaintMode::GPencil
        | PaintMode::VertexGPencil
        | PaintMode::SculptGPencil
        | PaintMode::WeightGPencil => true,
        PaintMode::SculptCurves | PaintMode::Texture2D | PaintMode::Invalid => false,
    }
}
pub fn supports_symmetry_tiling(mode: PaintMode, brush: &Brush, experimental_3d_paint: bool) -> bool {
    match mode {
        PaintMode::Sculpt => true,
        PaintMode::Texture3D => {
            experimental_3d_paint && brush.implements_3d_texture_paint
        }
        _ => false,
    }
}

/// Grid paint mask sample at a coarser level.
pub fn paint_grid_paint_mask(data: &[f32], mask_level: u32, level: u32, x: usize, y: usize) -> f32 {
    // CCG: grid size = 2^level + 1; factor between levels = 2^(mask-level).
    let factor = 1usize << mask_level.saturating_sub(level);
    let grid_size = (1usize << mask_level) + 1;
    data.get((y * factor) * grid_size + x * factor)
        .copied()
        .unwrap_or(0.0)
}

// --- Rake rotation ---

fn rake_rotation_spacing(brush: &Brush, in_stroke: bool, is_first_dab: bool) -> f32 {
    let spacing = if brush.sculpt_brush_type == SCULPT_BRUSH_TYPE_CLAY_STRIPS {
        1.0
    } else {
        20.0
    };
    if !in_stroke {
        spacing.max(20.0)
    } else if is_first_dab {
        spacing.min(4.0)
    } else {
        spacing
    }
}
fn rake_rotation_active(mode: PaintMode, brush: &Brush) -> bool {
    matches!(
        mode,
        PaintMode::Sculpt | PaintMode::Vertex | PaintMode::Texture2D | PaintMode::Texture3D
    ) && (brush.has_cube_tip || brush.primary_tex != 0 || brush.mask_tex != 0)
        && brush.supports_rake
        && brush.tip_flags & BRUSH_TIP_RAKE != 0
}
pub fn paint_update_brush_rake_rotation(
    paint: &mut Paint,
    mode: PaintMode,
    brush: &Brush,
    rotation: f32,
) {
    paint.runtime.brush_rotation = if rake_rotation_active(mode, brush) {
        rotation
    } else {
        0.0
    };
}
/// Update rake rotation from mouse movement; true if it changed (or rake
/// is inactive, matching upstream).
pub fn paint_calculate_rake_rotation(
    paint: &mut Paint,
    mode: PaintMode,
    brush: &Brush,
    mouse_pos: [f32; 2],
    in_stroke: bool,
    is_first_dab: bool,
) -> bool {
    if !rake_rotation_active(mode, brush) {
        paint.runtime.brush_rotation = 0.0;
        return true;
    }
    let r = rake_rotation_spacing(brush, in_stroke, is_first_dab);
    let dpos = [
        mouse_pos[0] - paint.runtime.last_rake[0],
        mouse_pos[1] - paint.runtime.last_rake[1],
    ];
    if dpos[0] * dpos[0] + dpos[1] * dpos[1] >= r * r {
        let rotation = dpos[1].atan2(dpos[0]) + std::f32::consts::FRAC_PI_2;
        paint.runtime.last_rake = mouse_pos;
        paint.runtime.last_rake_angle = rotation;
        paint_update_brush_rake_rotation(paint, mode, brush, rotation);
        true
    } else {
        let last = paint.runtime.last_rake_angle;
        paint_update_brush_rake_rotation(paint, mode, brush, last);
        false
    }
}

// --- Sculpt session (bookkeeping subset) ---

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ActiveVert {
    #[default]
    None,
    Index(i32),
    /// Dynamic-topology vertex identity + its index.
    BMesh { id: u64, index: i32 },
}

#[derive(Debug, Default)]
pub struct SculptSession {
    pub mode_type: u16,
    pub has_bmesh: bool,
    pub has_pbvh: bool,
    pub pbvh_is_grids: bool,
    pub pbvh_is_bmesh: bool,
    pub deform_modifiers_active: bool,
    pub shapekey_active: bool,
    pub deform_positions: Arc<Vec<[f32; 3]>>,
    pub deform_imats: Vec<[[f32; 3]; 3]>,
    pub vert_normals_deform: Vec<[f32; 3]>,
    pub face_normals_deform: Vec<[f32; 3]>,
    pub preview_verts: Vec<[f32; 3]>,
    pub last_paint_canvas_key: Option<String>,
    active_vert: ActiveVert,
    last_active_vert: ActiveVert,
    pub active_grid_index: Option<usize>,
    pub active_face_index: Option<usize>,
    pub persistent_grids_num: i32,
    pub persistent_grid_size: i32,
}

impl SculptSession {
    pub fn new() -> Self {
        Self {
            persistent_grids_num: -1,
            persistent_grid_size: -1,
            ..Default::default()
        }
    }
    pub fn free_deform_mats(&mut self) {
        self.deform_positions = Arc::new(Vec::new());
        self.deform_imats.clear();
        self.vert_normals_deform.clear();
        self.face_normals_deform.clear();
    }
    pub fn deform_positions_set(&mut self, positions: Vec<[f32; 3]>) {
        self.deform_positions = Arc::new(positions);
    }
    /// Mutable deform positions, copying first if shared.
    pub fn deform_positions_for_write(&mut self) -> &mut Vec<[f32; 3]> {
        Arc::make_mut(&mut self.deform_positions)
    }
    pub fn free_pbvh(&mut self) {
        self.has_pbvh = false;
        self.preview_verts.clear();
        self.clear_active_elements(false);
    }
    pub fn active_vert(&self) -> ActiveVert {
        self.active_vert
    }
    pub fn last_active_vert(&self) -> ActiveVert {
        self.last_active_vert
    }
    pub fn active_vert_index(&self) -> i32 {
        match self.active_vert {
            ActiveVert::Index(i) => i,
            ActiveVert::BMesh { index, .. } => index,
            ActiveVert::None => -1,
        }
    }
    pub fn last_active_vert_index(&self) -> i32 {
        match self.last_active_vert {
            ActiveVert::Index(i) => i,
            ActiveVert::BMesh { index, .. } => index,
            ActiveVert::None => -1,
        }
    }
    /// Position from evaluated positions (or BMesh coords supplied by caller).
    pub fn active_vert_position(
        &self,
        positions: &[[f32; 3]],
        bmesh_position: Option<[f32; 3]>,
    ) -> [f32; 3] {
        match self.active_vert {
            ActiveVert::Index(i) => positions
                .get(i as usize)
                .copied()
                .unwrap_or([f32::INFINITY; 3]),
            ActiveVert::BMesh { .. } => bmesh_position.unwrap_or([f32::INFINITY; 3]),
            ActiveVert::None => [f32::INFINITY; 3],
        }
    }
    pub fn clear_active_elements(&mut self, persist_last_active: bool) {
        if persist_last_active {
            if self.active_vert != ActiveVert::None {
                self.last_active_vert = self.active_vert;
            }
        } else {
            self.last_active_vert = ActiveVert::None;
        }
        self.active_vert = ActiveVert::None;
        self.active_grid_index = None;
        self.active_face_index = None;
    }
    pub fn set_active_vert(&mut self, vert: ActiveVert) {
        self.active_vert = vert;
    }
    /// Persistent multires data is usable only if grid topology still matches.
    pub fn persistent_multires_usable(&self, grids_num: i32, grid_size: i32) -> bool {
        self.persistent_grids_num != -1
            && self.persistent_grid_size != -1
            && self.persistent_grids_num == grids_num
            && self.persistent_grid_size == grid_size
    }
    pub fn use_dyntopo(&self) -> bool {
        self.has_bmesh
    }
    /// Whether the PBVH can be drawn directly (see upstream rules).
    pub fn use_pbvh_draw(&self, external_engine: bool) -> bool {
        if self.mode_type != OB_MODE_SCULPT || !self.has_pbvh {
            return false;
        }
        if self.pbvh_is_bmesh {
            !external_engine
        } else if self.pbvh_is_grids {
            true
        } else {
            !(self.shapekey_active || self.deform_modifiers_active || external_engine)
        }
    }
}

pub fn sculpt_grid_num_verts(grids_num: usize, grid_size: usize) -> usize {
    grids_num * grid_size * grid_size
}
pub fn sculpt_grid_num_faces(grids_num: usize, grid_size: usize) -> usize {
    grids_num * (grid_size - 1) * (grid_size - 1)
}

/// Multires-active decision: sculpt mode, enabled multires with level > 0,
/// no dyntopo, displacement layer present (or auto-created).
#[allow(clippy::too_many_arguments)]
pub fn sculpt_multires_active(
    has_bmesh: bool,
    has_mdisps: bool,
    auto_create_mdisps: bool,
    object_mode: u16,
    multires_enabled: bool,
    sculpt_level: i32,
    use_sculpt_base_mesh: bool,
) -> bool {
    if has_bmesh {
        return false;
    }
    if !has_mdisps && !auto_create_mdisps {
        return false;
    }
    if object_mode & OB_MODE_SCULPT == 0 {
        return false;
    }
    multires_enabled && sculpt_level > 0 && !use_sculpt_base_mesh
}

/// One modifier in the stack, for deform-activity decisions.
#[derive(Clone, Copy, Debug)]
pub struct ModifierInfo {
    pub enabled_realtime: bool,
    pub is_multires: bool,
    pub use_sculpt_base_mesh: bool,
    pub is_shape_key: bool,
    pub only_deform: bool,
}

/// Whether supported deformation modifiers are active.
pub fn sculpt_modifiers_active(
    has_bmesh: bool,
    multires_active: bool,
    shape_locked: bool,
    has_shape_key: bool,
    shape_number: i32,
    object_mode: u16,
    sculpt_flags: i32,
    modifiers: &[ModifierInfo],
) -> bool {
    if has_bmesh || multires_active {
        return false;
    }
    if !shape_locked && has_shape_key && shape_number != 0 {
        return true;
    }
    for md in modifiers {
        if !md.enabled_realtime {
            continue;
        }
        if md.is_multires && object_mode & OB_MODE_SCULPT != 0 && !md.use_sculpt_base_mesh {
            continue;
        }
        if md.is_shape_key {
            continue;
        }
        if md.only_deform {
            return true;
        }
        if sculpt_flags & SCULPT_ONLY_DEFORM == 0 {
            return true;
        }
    }
    false
}

/// Ensure a sculpt mask: grid mask data seeded from vertex mask when
/// multires is active, else a plain per-vertex mask attribute.
/// Returns per-corner grid masks (4 samples each) in the multires case.
pub fn sculpt_mask_layers_ensure(
    multires_level: Option<i32>,
    faces: &[Vec<usize>],
    corner_verts: &[usize],
    vert_mask: Option<&[f32]>,
) -> Option<Vec<[f32; 4]>> {
    let level = multires_level?;
    let _ = level.max(1);
    let mut grid_masks = vec![[0.0f32; 4]; corner_verts.len()];
    if let Some(mask) = vert_mask {
        for face in faces {
            if face.is_empty() {
                continue;
            }
            let avg: f32 =
                face.iter().map(|&c| mask[corner_verts[c]]).sum::<f32>() / face.len() as f32;
            for (pos, &corner) in face.iter().enumerate() {
                let vert = corner_verts[corner];
                let prev = corner_verts[face[(pos + face.len() - 1) % face.len()]];
                let next = corner_verts[face[(pos + 1) % face.len()]];
                grid_masks[corner] = [
                    avg,
                    (mask[vert] + mask[next]) * 0.5,
                    (mask[vert] + mask[prev]) * 0.5,
                    mask[vert],
                ];
            }
        }
    }
    Some(grid_masks)
}

/// Sync face visibility to per-corner grid hidden flags.
/// Returns `None` when nothing is hidden (grid flags can be freed).
pub fn sculpt_sync_face_visibility_to_grids(
    faces: &[Vec<usize>],
    hide_poly: &[bool],
    corners_num: usize,
) -> Option<Vec<bool>> {
    if hide_poly.iter().all(|h| !h) {
        return None;
    }
    let mut grid_hidden = vec![false; corners_num];
    for (i, face) in faces.iter().enumerate() {
        let hidden = hide_poly.get(i).copied().unwrap_or(false);
        for &corner in face {
            if corner < corners_num {
                grid_hidden[corner] = hidden;
            }
        }
    }
    Some(grid_hidden)
}

/// Random overlay colour for a face-set id (golden-ratio hue walk).
pub fn paint_face_set_overlay_color(face_set: i32, seed: i32) -> [u8; 4] {
    const GOLDEN_RATIO_CONJUGATE: f32 = 0.618_034;
    let mut hue = GOLDEN_RATIO_CONJUGATE * (face_set + seed % 10) as f32;
    hue -= hue.floor();
    let hash01 = |v: i32| {
        let mut h = (v as u32).wrapping_mul(0x27d4_eb2d);
        h ^= h >> 15;
        h = h.wrapping_mul(0x85eb_ca6b);
        h ^= h >> 13;
        (h >> 8) as f32 / (1u32 << 24) as f32
    };
    let sat = 0.6 + hash01(face_set + seed + 1) * 0.25;
    let val = 1.0 - hash01(face_set + seed + 2) * 0.35;
    let rgb = hsv_to_rgb([hue, sat, val]);
    [
        (rgb[0].clamp(0.0, 1.0) * 255.0) as u8,
        (rgb[1].clamp(0.0, 1.0) * 255.0) as u8,
        (rgb[2].clamp(0.0, 1.0) * 255.0) as u8,
        255,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_ops() {
        let mut palette = Palette::new("P");
        assert!(palette.fake_user);
        palette.color_add();
        palette.color_add();
        palette_color_set(&mut palette.colors[0], [1.0, 0.0, 0.0]);
        assert!((palette.colors[0].rgb[0] - 1.0).abs() < 1e-6);
        palette.active_color = 1;
        palette.color_remove(1);
        assert_eq!(palette.colors.len(), 1);
        assert_eq!(palette.active_color, 0);
        palette.clear();
        assert!(palette.colors.is_empty());
    }

    #[test]
    fn paint_curve_add_index() {
        let mut pc = PaintCurve::new("C");
        pc.clamp_endpoint_add_index(0);
        assert_eq!(pc.add_index, 0);
        pc.points.push(PaintCurvePoint::default());
        pc.clamp_endpoint_add_index(0);
        assert_eq!(pc.add_index, 1);
        pc.clamp_endpoint_add_index(3);
        assert_eq!(pc.add_index, 4);
    }

    #[test]
    fn ensure_and_mode_dispatch() {
        let mut ts = ToolSettings::default();
        assert!(!ts.paint_ensure(PaintMode::Sculpt));
        assert!(ts.paint_ensure(PaintMode::Sculpt));
        let paint = ts.paint_get_active_from_paintmode(PaintMode::Sculpt).unwrap();
        assert_eq!(paint.runtime.ob_mode, OB_MODE_SCULPT);
        assert_eq!(paint.runtime.asset_category, AssetCategory::MeshSculpt);
        assert!(paint.mesh_automasking_settings.is_some());
        assert_eq!(paint_object_mode_from_paintmode(PaintMode::Vertex), OB_MODE_VERTEX_PAINT);
        assert_eq!(
            paintmode_from_context(Some(OB_MODE_TEXTURE_PAINT), OB_MESH, false, false),
            PaintMode::Texture3D
        );
        assert_eq!(
            paintmode_from_tool(ToolSpace::Image, ToolMode::ImagePaint),
            PaintMode::Texture2D
        );
    }

    #[test]
    fn essentials_default_reference_and_resolution() {
        let mut ts = ToolSettings::default();
        ts.paint_ensure(PaintMode::Sculpt);
        let reference = brush_type_default_reference(AssetCategory::MeshSculpt, None).unwrap();
        assert_eq!(
            reference.relative_asset_identifier.as_deref(),
            Some("brushes/essentials_brushes-mesh_sculpt.blend/Brush/Draw")
        );
        let registry = vec![Brush {
            name: "Draw".into(),
            ob_mode: OB_MODE_SCULPT,
            asset_reference: Some(reference),
            ..Default::default()
        }];
        let paint = ts.paint_get_active_from_paintmode(PaintMode::Sculpt).unwrap();
        assert!(paint_brush_set_default(paint, &registry));
        assert_eq!(paint.brush.as_ref().unwrap().name, "Draw");
        // Wrong-mode brush cannot be set.
        let wrong = Brush {
            ob_mode: OB_MODE_VERTEX_PAINT,
            ..Default::default()
        };
        assert!(!paint_brush_set(paint, Some(wrong)));
    }

    #[test]
    fn overlay_flags() {
        let mut paint = Paint::default();
        paint.brush = Some(Brush::default());
        invalidate_overlay_all(&mut paint);
        assert_eq!(get_overlay_flags(&paint), overlay::INVALID_MASK);
        set_overlay_brush_override(&mut paint, BRUSH_OVERLAY_CURSOR_OVERRIDE_ON_STROKE);
        assert!(get_overlay_flags(&paint) & overlay::OVERRIDE_CURSOR != 0);
        set_overlay_brush_override(&mut paint, 0);
        assert_eq!(get_overlay_flags(&paint) & overlay::OVERRIDE_MASK, 0);
        reset_overlay_flag(&mut paint, overlay::INVALID_CURVE);
        assert_eq!(get_overlay_flags(&paint) & overlay::INVALID_CURVE, 0);
    }

    #[test]
    fn stroke_average_and_jitter() {
        let mut paint = Paint::default();
        stroke_set_location(&mut paint, [1.0, 2.0, 3.0]);
        stroke_track_location(&mut paint, [3.0, 4.0, 5.0]);
        assert_eq!(stroke_get_average(&paint, [9.0; 3]), [2.0, 3.0, 4.0]);
        let jitter = BrushColorJitterSettings::default();
        let color = paint_randomize_color(&jitter, [0.5; 3], 10.0, 1.0, [1.0, 0.0, 0.0]);
        assert!((color[0] - 1.0).abs() < 0.05);
    }

    #[test]
    fn rake_rotation_threshold() {
        let brush = Brush {
            primary_tex: 1,
            supports_rake: true,
            tip_flags: BRUSH_TIP_RAKE,
            ..Default::default()
        };
        let mut paint = Paint::default();
        assert!(!paint_calculate_rake_rotation(
            &mut paint,
            PaintMode::Sculpt,
            &brush,
            [5.0, 0.0],
            true,
            false
        ));
        assert!(paint_calculate_rake_rotation(
            &mut paint,
            PaintMode::Sculpt,
            &brush,
            [30.0, 0.0],
            true,
            false
        ));
        assert!((paint.runtime.brush_rotation - std::f32::consts::FRAC_PI_2).abs() < 1e-5);
    }

    #[test]
    fn sculpt_session_bookkeeping() {
        let mut ss = SculptSession::new();
        ss.mode_type = OB_MODE_SCULPT;
        ss.has_pbvh = true;
        assert!(ss.use_pbvh_draw(false));
        assert!(!ss.use_pbvh_draw(true) || ss.pbvh_is_grids);
        ss.set_active_vert(ActiveVert::Index(3));
        assert_eq!(ss.active_vert_index(), 3);
        ss.clear_active_elements(true);
        assert_eq!(ss.last_active_vert_index(), 3);
        assert_eq!(sculpt_grid_num_verts(2, 5), 50);
        assert_eq!(sculpt_grid_num_faces(2, 5), 32);
        let color = paint_face_set_overlay_color(7, 0);
        assert_eq!(color[3], 255);
    }

    #[test]
    fn selection_tests() {
        let ob = ObjectInfo {
            object_type: OB_MESH,
            mode: OB_MODE_WEIGHT_PAINT,
            has_data: true,
            mesh_editflag: ME_EDIT_PAINT_FACE_SEL | ME_EDIT_PAINT_VERT_SEL,
        };
        assert!(paint_select_face_test(Some(&ob)));
        assert!(paint_select_vert_test(Some(&ob)));
        assert!(paint_always_hide_test(Some(&ob)));
        assert!(!paint_select_face_test(None));
    }
}
