//! Shared paint-stroke engine: spacing/jitter/dash, sample smoothing,
//! line/curve strokes, modal/exec state machine and brush-tool polls.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/paint_stroke.cc";
pub const ORIGINAL_LINES: u32 = 1769;
pub const STATUS: &str = "written-partial: mode-data stroke callbacks (sculpt/GP/curves), raycast location, cursor GPU drawing, timers";
pub const PAINT_STROKE_MODAL_CANCEL: i32 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PaintMode { #[default] Invalid, Sculpt, Vertex, Weight, Texture, CurvesSculpt, GreasePencil }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BrushStrokeMode { #[default] Normal, Invert }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OpStatus { Finished, Cancelled, #[default] RunningModal }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BrushStrokeProps {
    pub space_stroke: bool, pub spacing: f32, pub spacing_pressure: bool,
    pub jitter: f32, pub jitter_pressure: bool, pub dash_ratio: f32,
    pub dash_samples: i32, pub smooth_stroke: bool, pub smooth_factor: f32,
    pub anchored: bool, pub rake: bool, pub dynamic_size: bool,
    pub dynamic_tex_coords: bool, pub requires_location: bool,
    pub raycast_original: bool, pub grab_tool: bool, pub curves_tool_uses_spacing: bool,
}
pub fn paint_brush_type_require_location(b: &BrushStrokeProps) -> bool { b.requires_location }
pub fn paint_stroke_use_scene_spacing(b: &BrushStrokeProps, mode: PaintMode) -> bool {
    b.space_stroke && matches!(mode, PaintMode::Sculpt | PaintMode::CurvesSculpt)
}
pub fn paint_brush_type_raycast_original(b: &BrushStrokeProps) -> bool { b.raycast_original }
pub fn paint_brush_type_require_inbetween_mouse_events(b: &BrushStrokeProps) -> bool {
    b.space_stroke || b.jitter > 0.0
}
pub fn paint_stroke_use_dash(b: &BrushStrokeProps) -> bool { b.dash_ratio > 0.0 && b.dash_samples > 0 }
pub fn paint_stroke_use_jitter(mode: PaintMode, b: &BrushStrokeProps, _invert: bool) -> bool {
    b.jitter > 0.0 && mode != PaintMode::Invalid
}
pub fn paint_stroke_jitter_pos(mouse: [f32; 2], jitter: f32, pressure: f32,
                               use_pressure: bool, rand: [f32; 2]) -> [f32; 2] {
    let amount = if use_pressure { jitter * pressure } else { jitter };
    [mouse[0] + (rand[0] - 0.5) * 2.0 * amount,
     mouse[1] + (rand[1] - 0.5) * 2.0 * amount]
}
pub fn curves_sculpt_brush_uses_spacing(b: &BrushStrokeProps) -> bool { b.curves_tool_uses_spacing }
pub fn paint_space_stroke_enabled(b: &BrushStrokeProps, mode: PaintMode) -> bool {
    b.space_stroke && (mode != PaintMode::CurvesSculpt || curves_sculpt_brush_uses_spacing(b))
}
pub fn sculpt_is_grab_tool(b: &BrushStrokeProps) -> bool { b.grab_tool }
pub fn paint_supports_dynamic_size(b: &BrushStrokeProps, _mode: PaintMode) -> bool { b.dynamic_size }
pub fn paint_supports_smooth_stroke(b: &BrushStrokeProps, mode: PaintMode) -> bool {
    b.smooth_stroke && !sculpt_is_grab_tool(b) && mode != PaintMode::Invalid
}
pub fn paint_supports_texture(mode: PaintMode) -> bool {
    matches!(mode, PaintMode::Sculpt | PaintMode::Texture | PaintMode::Vertex | PaintMode::Weight)
}
pub fn paint_supports_dynamic_tex_coords(b: &BrushStrokeProps, _mode: PaintMode) -> bool {
    b.dynamic_tex_coords
}

/// Spacing in pixels: brush size scaled by spacing percent, pressure-aware.
pub fn paint_space_stroke_spacing(brush_size: f32, spacing_percent: f32, pressure: f32,
                                  use_pressure: bool) -> f32 {
    let base = brush_size * spacing_percent.max(0.0) / 100.0;
    let scaled = if use_pressure { base * pressure.clamp(0.0, 1.0) } else { base };
    scaled.max(1.0)
}
pub fn paint_stroke_overlapped_curve(_brush: &BrushStrokeProps, x: f32, spacing: f32) -> f32 {
    if spacing <= 0.0 { return 0.0; }
    (1.0 - (x / spacing).clamp(0.0, 1.0)).max(0.0)
}
pub fn paint_stroke_integrate_overlap(_brush: &BrushStrokeProps, factor: f32) -> f32 {
    factor.clamp(0.0, 1.0)
}
pub fn paint_smooth_stroke(b: &BrushStrokeProps, last: [f32; 2], mouse: [f32; 2]) -> [f32; 2] {
    let f = b.smooth_factor.clamp(0.0, 1.0);
    [last[0] + (mouse[0] - last[0]) * (1.0 - f),
     last[1] + (mouse[1] - last[1]) * (1.0 - f)]
}
pub fn paint_stroke_line_constrain(start: [f32; 2], mouse: [f32; 2]) -> [f32; 2] {
    // Snap to horizontal/vertical/diagonal by dominant direction.
    let d = [mouse[0] - start[0], mouse[1] - start[1]];
    let (ax, ay) = (d[0].abs(), d[1].abs());
    if ax > 2.0 * ay { [mouse[0], start[1]] }
    else if ay > 2.0 * ax { [start[0], mouse[1]] }
    else { let m = (ax + ay) / 2.0; [start[0] + m * d[0].signum(), start[1] + m * d[1].signum()] }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PaintSample { pub mouse: [f32; 2], pub pressure: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StrokeStep { pub mouse: [f32; 2], pub pressure: f32, pub size: f32,
    pub tilt: [f32; 2], pub location: [f32; 3] }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PaintStroke {
    pub mode: PaintMode, pub brush: BrushStrokeProps, pub brush_size: f32,
    pub stroke_mode: BrushStrokeMode, pub samples: Vec<PaintSample>,
    pub steps: Vec<StrokeStep>, pub stroke_distance: f32, pub stroke_started: bool,
    pub stroke_init: bool, pub input_init: bool, pub last_mouse: [f32; 2],
    pub initial_mouse: [f32; 2], pub last_pressure: f32, pub constrain_line: bool,
    pub cancelled: bool, pub finished: bool, pub dash_count: i32,
}
impl PaintStroke {
    pub fn new(mode: PaintMode, brush: BrushStrokeProps, brush_size: f32) -> Self {
        Self { mode, brush, brush_size, ..Default::default() }
    }
    pub fn add_sample(&mut self, mouse: [f32; 2], pressure: f32, max_samples: usize) {
        self.samples.push(PaintSample { mouse, pressure });
        if max_samples > 0 && self.samples.len() > max_samples {
            self.samples.drain(0..self.samples.len() - max_samples);
        }
    }
    pub fn calc_average_sample(&self) -> PaintSample {
        if self.samples.is_empty() { return PaintSample::default(); }
        let n = self.samples.len() as f32;
        let mut avg = PaintSample::default();
        for s in &self.samples { avg.mouse[0] += s.mouse[0]; avg.mouse[1] += s.mouse[1]; avg.pressure += s.pressure; }
        avg.mouse[0] /= n; avg.mouse[1] /= n; avg.pressure /= n; avg
    }
    pub fn add_step(&mut self, mouse: [f32; 2], pressure: f32) {
        if paint_stroke_use_dash(&self.brush) {
            self.dash_count += 1;
            let cycle = self.brush.dash_samples.max(1);
            let on = (cycle as f32 * self.brush.dash_ratio.clamp(0.0, 1.0)).ceil() as i32;
            if (self.dash_count % cycle) >= on.max(1) { return; }
        }
        self.steps.push(StrokeStep { mouse, pressure, size: self.brush_size,
            tilt: [0.0, 0.0], location: [mouse[0], mouse[1], 0.0] });
        self.stroke_started = true;
    }
    /// Emit evenly spaced steps from last mouse toward `mouse`; returns count.
    pub fn space_stroke(&mut self, mouse: [f32; 2], pressure: f32) -> usize {
        if !self.input_init {
            self.input_init = true; self.initial_mouse = mouse; self.last_mouse = mouse;
            self.add_step(mouse, pressure); return 1;
        }
        let spacing = paint_space_stroke_spacing(self.brush_size, self.brush.spacing,
            pressure, self.brush.spacing_pressure);
        let d = [mouse[0] - self.last_mouse[0], mouse[1] - self.last_mouse[1]];
        let dist = (d[0]*d[0] + d[1]*d[1]).sqrt();
        if dist < spacing { return 0; }
        let count = (dist / spacing).floor() as usize;
        let start = self.last_mouse;
        for i in 1..=count {
            let t = spacing * i as f32 / dist;
            self.add_step([start[0] + d[0]*t, start[1] + d[1]*t], pressure);
        }
        self.stroke_distance += spacing * count as f32;
        let t = spacing * count as f32 / dist;
        self.last_mouse = [start[0] + d[0]*t, start[1] + d[1]*t];
        self.last_pressure = pressure;
        count
    }
    pub fn update(&mut self, mouse: [f32; 2], pressure: f32) -> bool {
        let mouse = if self.constrain_line { paint_stroke_line_constrain(self.initial_mouse, mouse) }
            else if paint_supports_smooth_stroke(&self.brush, self.mode) && self.input_init {
                paint_smooth_stroke(&self.brush, self.last_mouse, mouse)
            } else { mouse };
        self.add_sample(mouse, pressure, 16);
        if paint_space_stroke_enabled(&self.brush, self.mode) {
            self.space_stroke(mouse, pressure) > 0
        } else {
            self.input_init = true; self.last_mouse = mouse;
            self.add_step(mouse, pressure); true
        }
    }
    pub fn lines_spacing(&mut self, from: [f32; 2], to: [f32; 2], pressure: f32) {
        self.input_init = true; self.initial_mouse = from; self.last_mouse = from;
        self.add_step(from, pressure);
        self.space_stroke(to, pressure);
    }
    pub fn line_end(&mut self, mouse: [f32; 2], pressure: f32) {
        self.lines_spacing(self.initial_mouse, mouse, pressure);
    }
    pub fn curve_end(&mut self, curve_points: &[[f32; 2]], pressure: f32) -> bool {
        if curve_points.len() < 2 { return false; }
        self.input_init = true; self.last_mouse = curve_points[0];
        self.initial_mouse = curve_points[0];
        self.add_step(curve_points[0], pressure);
        for p in &curve_points[1..] { self.space_stroke(*p, pressure); }
        true
    }
    pub fn done(&mut self, is_cancel: bool) {
        if is_cancel { self.cancelled = true; self.steps.clear(); }
        self.finished = true;
    }
    pub fn finish(&mut self) { self.done(false); }
    pub fn cancel(&mut self) { self.done(true); }
    pub fn modal(&mut self, event: StrokeEvent, mouse: [f32; 2], pressure: f32) -> OpStatus {
        match event {
            StrokeEvent::MouseMove => { self.update(mouse, pressure); OpStatus::RunningModal }
            StrokeEvent::Confirm => { self.finish(); OpStatus::Finished }
            StrokeEvent::Cancel => { self.cancel(); OpStatus::Cancelled }
        }
    }
    pub fn exec(&mut self, points: &[[f32; 2]], pressure: f32) -> OpStatus {
        for p in points { self.update(*p, pressure); }
        self.finish(); OpStatus::Finished
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrokeEvent { MouseMove, Confirm, Cancel }
pub fn print_pressure_status_enabled(debug_flag: bool) -> bool { debug_flag }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ToolPollContext { pub has_area: bool, pub has_region: bool,
    pub tool_is_brush: bool, pub mode: PaintMode }
pub fn paint_brush_tool_poll(c: &ToolPollContext) -> bool {
    c.has_area && c.has_region && c.tool_is_brush && c.mode != PaintMode::Invalid
}
pub fn paint_brush_cursor_poll(c: &ToolPollContext) -> bool { paint_brush_tool_poll(c) }
/// Draw-plan for smooth/line cursor helpers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CursorPlan { SmoothCircle, Line, None }
pub fn paint_draw_smooth_cursor(enabled: bool) -> CursorPlan {
    if enabled { CursorPlan::SmoothCircle } else { CursorPlan::None }
}
pub fn paint_draw_line_cursor(constrain: bool) -> CursorPlan {
    if constrain { CursorPlan::Line } else { CursorPlan::None }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn spaced() -> PaintStroke {
        let b = BrushStrokeProps { space_stroke: true, spacing: 50.0, ..Default::default() };
        PaintStroke::new(PaintMode::Sculpt, b, 20.0)
    }
    #[test] fn spacing_steps() {
        let mut s = spaced();
        assert_eq!(s.space_stroke([0.0, 0.0], 1.0), 1);
        // spacing = 20 * 50% = 10 px; 35 px move -> 3 steps.
        assert_eq!(s.space_stroke([35.0, 0.0], 1.0), 3);
        assert_eq!(s.steps.len(), 4);
        assert_eq!(s.last_mouse, [30.0, 0.0]);
    }
    #[test] fn average_and_cancel() {
        let mut s = spaced();
        s.add_sample([0.0, 0.0], 0.0, 16); s.add_sample([2.0, 4.0], 1.0, 16);
        let avg = s.calc_average_sample();
        assert_eq!(avg.mouse, [1.0, 2.0]); assert_eq!(avg.pressure, 0.5);
        s.update([0.0, 0.0], 1.0); s.cancel();
        assert!(s.cancelled && s.steps.is_empty());
    }
    #[test] fn line_constrain_and_caps() {
        assert_eq!(paint_stroke_line_constrain([0.0,0.0], [10.0, 1.0]), [10.0, 0.0]);
        assert!(paint_supports_texture(PaintMode::Texture));
        assert!(!paint_supports_texture(PaintMode::GreasePencil));
        assert_eq!(paint_space_stroke_spacing(20.0, 50.0, 0.5, true), 5.0);
    }
}
