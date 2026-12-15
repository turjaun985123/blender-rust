//! PAINT_OT_image_paint operator: 2D image stroke, 3D projection stroke and
//! experimental stroke dispatch, gradient line, preconditions, over stand-ins.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/sculpt_paint/mesh/paint_image_ops_paint.cc";
pub const ORIGINAL_LINES: u32 = 997;
pub const STATUS: &str = "written-partial: real stroke system/BVH raycast, GPU gradient line, paint_2d/paint_proj backends and undo pushes are stand-ins; experimental stroke is logic-level";

pub const IMAGEPAINT_DRAWING: u32 = 1 << 0;
pub const IMAGEPAINT_PROJECT_LAYER_STENCIL: u32 = 1 << 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrushType { Draw, Fill, Clone, Smear, Soften, Mask }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrokeMethod { Dots, Airbrush, DragDot, Anchored, Line, Curve }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrushStrokeMode { Normal, Invert, Smooth }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrushSwitchMode { None, Primary, Secondary }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { Finished, Cancelled, RunningModal, PassThrough }

#[derive(Clone, Debug)]
pub struct Brush {
    pub brush_type: BrushType,
    pub stroke_method: StrokeMethod,
    pub use_gradient: bool,
    pub accumulate: bool,
    pub alpha: f32,
    pub radius: f32,
    pub use_alpha_pressure: bool,
    pub use_size_pressure: bool,
    pub tex_initialized: bool,
}
impl Default for Brush {
    fn default() -> Self {
        Self { brush_type: BrushType::Draw, stroke_method: StrokeMethod::Dots,
               use_gradient: false, accumulate: false, alpha: 1.0, radius: 25.0,
               use_alpha_pressure: false, use_size_pressure: false, tex_initialized: false }
    }
}

/// brush_use_accumulate: non-draw/fill/clone brushes always accumulate;
/// draw-like only with BRUSH_ACCUMULATE.
pub fn brush_use_accumulate(brush: &Brush) -> bool {
    if !matches!(brush.brush_type, BrushType::Draw | BrushType::Fill | BrushType::Clone) {
        return true;
    }
    brush.accumulate
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PaintGradientData {
    pub start_mouse: [f32; 2],
    pub prev_mouse: [f32; 2],
    pub draw_handle_active: bool,
}
impl PaintGradientData {
    pub fn begin(&mut self, mouse: [f32; 2], brush: &Brush) {
        self.start_mouse = mouse;
        self.prev_mouse = mouse;
        // Gradient line overlay only for gradient fill.
        self.draw_handle_active =
            brush.brush_type == BrushType::Fill && brush.use_gradient;
    }
    /// Two passes upstream: black underlay then white line, offset by region.
    pub fn gradient_draw_line(&self, region_origin: [f32; 2]) -> [([f32; 2], [f32; 2], [u8; 4]); 2] {
        let a = [self.start_mouse[0] + region_origin[0], self.start_mouse[1] + region_origin[1]];
        let b = [self.prev_mouse[0] + region_origin[0], self.prev_mouse[1] + region_origin[1]];
        [(a, b, [0, 0, 0, 255]), (a, b, [255, 255, 255, 255])]
    }
}

#[derive(Clone, Copy, Debug)]
pub struct StrokeStep { pub mouse: [f32; 2], pub pressure: f32, pub size: f32 }
#[derive(Clone, Debug, Default)]
pub struct StrokeRecord {
    pub segments: Vec<([f32; 2], [f32; 2], f32, f32)>, // from,to,alpha,size
    pub redraws: Vec<bool>,
    pub distance: f32,
    pub flipped: bool,
}
impl StrokeRecord {
    fn push(&mut self, from: [f32; 2], to: [f32; 2], alpha: f32, size: f32) {
        self.distance += ((to[0] - from[0]).powi(2) + (to[1] - from[1]).powi(2)).sqrt();
        self.segments.push((from, to, alpha, size));
    }
}

#[derive(Clone, Debug, Default)]
pub struct PaintSettings { pub flag: u32, pub overlap_factor: f32 }

/// Shared stroke behaviour for ImagePaintStroke (2D) and TexturePaintStroke (3D).
#[derive(Clone, Debug)]
pub struct PaintStrokeCore {
    pub gradient_data: PaintGradientData,
    pub handle_alive: bool,
    pub record: StrokeRecord,
    pub is_3d: bool,
}
impl PaintStrokeCore {
    pub fn new(is_3d: bool) -> Self {
        Self { gradient_data: PaintGradientData::default(), handle_alive: false,
               record: StrokeRecord::default(), is_3d }
    }
    /// test_start: create backend handle; fail if none; set DRAWING flag.
    pub fn test_start(&mut self, mouse: [f32; 2], brush: &Brush,
                      settings: &mut PaintSettings, backend_ok: bool,
                      mesh_data_ok: bool) -> bool {
        if self.is_3d && !mesh_data_ok { return false; } // ED_paint_proj_mesh_data_check
        self.gradient_data.begin(mouse, brush);
        self.handle_alive = backend_ok;
        if !self.handle_alive { return false; }
        settings.flag |= IMAGEPAINT_DRAWING;
        true
    }
    pub fn test_cancel(&self) -> bool { true }
    pub fn get_location(&self) -> [f32; 3] { [0.0; 3] } // dummy upstream

    /// update_step: fill defers to stroke end; alpha = start*pressure_curve*
    /// (accumulate ? overlap : 1), clamped >=0, restored after the dab;
    /// drag-dot/anchored dab from start mouse, else from prev mouse.
    pub fn update_step(&mut self, brush: &mut Brush, settings: &PaintSettings,
                       step: StrokeStep) {
        if brush.brush_type == BrushType::Fill {
            self.gradient_data.prev_mouse = step.mouse;
            return;
        }
        let alphafac = if brush.accumulate { settings.overlap_factor } else { 1.0 };
        let start_alpha = brush.alpha;
        let pressure = if brush.use_alpha_pressure {
            step.pressure.clamp(0.0, 1.0) // curve_strength stand-in: identity
        } else { 1.0 };
        brush.alpha = (start_alpha * pressure * alphafac).max(0.0);
        let from = if matches!(brush.stroke_method, StrokeMethod::DragDot | StrokeMethod::Anchored) {
            self.gradient_data.start_mouse
        } else {
            self.gradient_data.prev_mouse
        };
        let size = if brush.use_size_pressure { step.size } else { brush.radius };
        self.record.push(from, step.mouse, brush.alpha, size);
        self.gradient_data.prev_mouse = step.mouse;
        brush.alpha = start_alpha; // restore
    }

    pub fn redraw(&mut self, final_: bool) { self.record.redraws.push(final_); }

    /// done: clear DRAWING; fill paints start->prev once with two redraws
    /// (GPU update + notification); cancel discards undo push.
    pub fn done(&mut self, brush: &mut Brush, settings: &mut PaintSettings,
                is_cancel: bool) -> bool {
        if !self.handle_alive {
            brush.tex_initialized = false;
            return false;
        }
        settings.flag &= !IMAGEPAINT_DRAWING;
        self.gradient_data.draw_handle_active = false;
        if brush.brush_type == BrushType::Fill {
            let (a, b) = (self.gradient_data.start_mouse, self.gradient_data.prev_mouse);
            self.record.push(a, b, brush.alpha, brush.radius);
            self.redraw(false);
            self.redraw(true);
        }
        self.handle_alive = false;
        !is_cancel // undo pushed only when not cancelled
    }
}

pub type ImagePaintStroke = PaintStrokeCore;
pub type TexturePaintStroke = PaintStrokeCore;

// ---- Experimental stroke ---------------------------------------------------
#[derive(Clone, Debug, Default)]
pub struct TexturePaintData {
    pub has_image_data: bool,
    pub has_mask_image: bool,
    pub limit_stroke_opacity: bool,
    pub stroke_opacity_used: f32,
}
#[derive(Clone, Debug)]
pub struct ExperimentalTexturePaintStroke {
    pub core: PaintStrokeCore,
    pub data: TexturePaintData,
    pub hit_location: Option<[f32; 3]>,
}
impl ExperimentalTexturePaintStroke {
    pub fn new() -> Self {
        Self { core: PaintStrokeCore::new(true), data: TexturePaintData::default(),
               hit_location: None }
    }
    /// test_start: BVH hit required; image data required (mask brush needs
    /// mask image); stencil layer requires mask image for non-mask brushes.
    pub fn test_start(&mut self, mouse: [f32; 2], brush: &Brush,
                      settings: &mut PaintSettings, hit: Option<[f32; 3]>) -> bool {
        self.hit_location = hit;
        if hit.is_none() { return false; }
        if !self.data.has_image_data { return false; }
        if brush.brush_type == BrushType::Mask && !self.data.has_mask_image { return false; }
        if brush.brush_type != BrushType::Mask
            && settings.flag & IMAGEPAINT_PROJECT_LAYER_STENCIL != 0
            && !self.data.has_mask_image {
            return false;
        }
        self.data.limit_stroke_opacity = !brush_use_accumulate(brush);
        self.data.stroke_opacity_used = 0.0;
        self.core.test_start(mouse, brush, settings, true, true)
    }
    /// do_brush_action with stroke-opacity limiting for non-accumulating brushes.
    pub fn do_brush_action(&mut self, brush: &Brush, step: StrokeStep) -> f32 {
        let mut alpha = brush.alpha;
        if self.data.limit_stroke_opacity {
            let remaining = (brush.alpha - self.data.stroke_opacity_used).max(0.0);
            alpha = alpha.min(remaining);
            self.data.stroke_opacity_used += alpha;
        }
        let from = self.core.gradient_data.prev_mouse;
        self.core.record.push(from, step.mouse, alpha, step.size);
        self.core.gradient_data.prev_mouse = step.mouse;
        alpha
    }
    pub fn update_step(&mut self, brush: &Brush, step: StrokeStep) {
        if brush.brush_type != BrushType::Fill { self.do_brush_action(brush, step); }
        else { self.core.gradient_data.prev_mouse = step.mouse; }
    }
    pub fn redraw(&mut self, _final: bool) {} // no-op upstream
    pub fn test_cancel(&self) -> bool { true }
    pub fn done(&mut self, brush: &mut Brush, settings: &mut PaintSettings,
                is_cancel: bool, stroke_started: bool) -> bool {
        if !stroke_started { self.core.handle_alive = false; }
        self.core.done(brush, settings, is_cancel)
    }
}
impl Default for ExperimentalTexturePaintStroke { fn default() -> Self { Self::new() } }

// ---- Operator dispatch -----------------------------------------------------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaintSpace { Image2d, View3d }
#[derive(Clone, Debug)]
pub struct PaintOperator {
    pub stroke: Option<PaintStrokeCore>,
    pub experimental: Option<ExperimentalTexturePaintStroke>,
    pub mode: BrushStrokeMode,
    pub brush_toggle: BrushSwitchMode,
}
impl PaintOperator {
    pub fn new(mode: BrushStrokeMode, toggle: BrushSwitchMode) -> Self {
        Self { stroke: None, experimental: None, mode, brush_toggle: toggle }
    }
}

/// create_paint_stroke: 3D region => texture stroke, image space => 2D stroke.
pub fn create_paint_stroke(space: PaintSpace, experimental: bool) -> PaintOperator {
    let mut op = PaintOperator::new(BrushStrokeMode::Normal, BrushSwitchMode::None);
    if experimental && space == PaintSpace::View3d {
        op.experimental = Some(ExperimentalTexturePaintStroke::new());
    } else {
        op.stroke = Some(PaintStrokeCore::new(space == PaintSpace::View3d));
    }
    op
}
pub fn get_paint_stroke(op: &PaintOperator) -> bool {
    op.stroke.is_some() || op.experimental.is_some()
}
pub fn should_check_before_stroke_creation(space: PaintSpace) -> bool {
    space == PaintSpace::View3d
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Preconditions {
    pub has_brush: bool,
    pub has_active_object: bool,
    pub mesh_data_ok: bool,
    pub image_ok: bool,
}
pub fn check_preconditions(space: PaintSpace, p: &Preconditions) -> bool {
    if !p.has_brush { return false; }
    match space {
        PaintSpace::View3d => p.has_active_object && p.mesh_data_ok,
        PaintSpace::Image2d => p.image_ok,
    }
}

pub fn paint_invoke(space: PaintSpace, experimental: bool, p: &Preconditions,
                    mouse: [f32; 2], brush: &Brush, settings: &mut PaintSettings)
    -> (OperatorStatus, PaintOperator) {
    let mut op = create_paint_stroke(space, experimental);
    if should_check_before_stroke_creation(space) && !check_preconditions(space, p) {
        return (OperatorStatus::Cancelled, op);
    }
    let ok = if let Some(exp) = op.experimental.as_mut() {
        exp.data.has_image_data = p.image_ok;
        exp.test_start(mouse, brush, settings, Some([0.0; 3]))
    } else if let Some(s) = op.stroke.as_mut() {
        s.test_start(mouse, brush, settings, true, p.mesh_data_ok)
    } else { false };
    if ok { (OperatorStatus::RunningModal, op) } else { (OperatorStatus::Cancelled, op) }
}
pub fn paint_exec() -> OperatorStatus { OperatorStatus::Finished }
pub fn paint_modal(op: &mut PaintOperator, brush: &mut Brush, settings: &PaintSettings,
                   step: StrokeStep, release: bool) -> OperatorStatus {
    if let Some(exp) = op.experimental.as_mut() {
        exp.update_step(brush, step);
    } else if let Some(s) = op.stroke.as_mut() {
        s.update_step(brush, settings, step);
    }
    if release { OperatorStatus::Finished } else { OperatorStatus::RunningModal }
}
pub fn paint_cancel(op: &mut PaintOperator, brush: &mut Brush, settings: &mut PaintSettings) {
    if let Some(exp) = op.experimental.as_mut() { exp.done(brush, settings, true, true); }
    if let Some(s) = op.stroke.as_mut() { s.done(brush, settings, true); }
}

#[derive(Clone, Copy, Debug)]
pub struct OperatorType {
    pub idname: &'static str, pub name: &'static str,
    pub properties: &'static [&'static str],
}
pub fn paint_ot_image_paint() -> OperatorType {
    OperatorType { idname: "PAINT_OT_image_paint", name: "Image Paint",
                   properties: &["mode", "brush_toggle", "stroke"] }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accumulate_rules() {
        let mut b = Brush::default();
        assert!(!brush_use_accumulate(&b));
        b.accumulate = true; assert!(brush_use_accumulate(&b));
        b.accumulate = false; b.brush_type = BrushType::Smear;
        assert!(brush_use_accumulate(&b));
    }
    #[test]
    fn fill_defers_and_alpha_restores() {
        let mut s = PaintStrokeCore::new(false);
        let mut settings = PaintSettings { flag: 0, overlap_factor: 0.5 };
        let mut b = Brush { brush_type: BrushType::Fill, use_gradient: true, ..Default::default() };
        assert!(s.test_start([0.0, 0.0], &b, &mut settings, true, true));
        assert!(s.gradient_data.draw_handle_active);
        s.update_step(&mut b, &settings, StrokeStep { mouse: [10.0, 0.0], pressure: 1.0, size: 5.0 });
        assert!(s.record.segments.is_empty());
        assert!(s.done(&mut b, &mut settings, false));
        assert_eq!(s.record.segments.len(), 1);
        assert_eq!(s.record.redraws, vec![false, true]);
        assert_eq!(settings.flag & IMAGEPAINT_DRAWING, 0);
    }
    #[test]
    fn opacity_limit_and_preconditions() {
        let mut exp = ExperimentalTexturePaintStroke::new();
        exp.data.has_image_data = true;
        let mut settings = PaintSettings::default();
        let b = Brush::default();
        assert!(exp.test_start([0.0, 0.0], &b, &mut settings, Some([0.0; 3])));
        assert!(exp.data.limit_stroke_opacity);
        assert_eq!(exp.do_brush_action(&b, StrokeStep { mouse: [1.0, 0.0], pressure: 1.0, size: 1.0 }), 1.0);
        assert_eq!(exp.do_brush_action(&b, StrokeStep { mouse: [2.0, 0.0], pressure: 1.0, size: 1.0 }), 0.0);
        assert!(!check_preconditions(PaintSpace::View3d, &Preconditions::default()));
    }
}
