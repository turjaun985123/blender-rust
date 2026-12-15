//! Color-band eyedroppers (`UI_OT_eyedropper_colorramp` drag-sample
//! and `UI_OT_eyedropper_colorramp_point` point-sample): collect
//! colors along a drag segment (Bresenham) or per click, build a
//! filtered color ramp from the samples, restore the initial band
//! on cancel, remove-last-point support.
//!
//! Pixel sampling is a supplied callback stand-in; segment walking,
//! ramp building/filtering and modal flow are real.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/eyedroppers/eyedropper_colorband.cc";
pub const ORIGINAL_LINES: u32 = 362;
pub const STATUS: &str = "written-partial: screen color sampling callback is a stand-in, cursor/modal handler recorded";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { RunningModal, Finished, Cancelled, PassThrough }

pub const MAX_COLORBAND_STOPS: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorBandStop { pub pos: f32, pub col: [f32; 4] }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ColorBand { pub stops: Vec<ColorBandStop> }
impl ColorBand {
    pub fn evaluate(&self, pos: f32) -> [f32; 4] {
        if self.stops.is_empty() { return [0.0, 0.0, 0.0, 1.0]; }
        if pos <= self.stops[0].pos { return self.stops[0].col; }
        if pos >= self.stops.last().unwrap().pos { return self.stops.last().unwrap().col; }
        for pair in self.stops.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if pos >= a.pos && pos <= b.pos {
                let fac = if b.pos > a.pos { (pos - a.pos) / (b.pos - a.pos) } else { 0.0 };
                let mut out = [0.0; 4];
                for i in 0..4 { out[i] = a.col[i] * (1.0 - fac) + b.col[i] * fac; }
                return out;
            }
        }
        self.stops.last().unwrap().col
    }
}

/// `BKE_colorband_init_from_table_rgba`: evenly spaced stops, with
/// optional filtering (moving-average denoise + stop cap) — upstream
/// always filters to avoid noise in the resulting band.
pub fn colorband_init_from_table_rgba(table: &[[f32; 4]], filter_samples: bool) -> ColorBand {
    if table.is_empty() { return ColorBand::default(); }
    let mut samples: Vec<[f32; 4]> = table.to_vec();
    if filter_samples && samples.len() > 2 {
        let src = samples.clone();
        for i in 0..samples.len() {
            let lo = i.saturating_sub(1);
            let hi = (i + 1).min(src.len() - 1);
            for c in 0..4 {
                samples[i][c] = (src[lo][c] + src[i][c] + src[hi][c]) / 3.0;
            }
        }
    }
    // Cap stop count by uniform resampling.
    if samples.len() > MAX_COLORBAND_STOPS {
        let mut capped = Vec::with_capacity(MAX_COLORBAND_STOPS);
        for i in 0..MAX_COLORBAND_STOPS {
            let idx = i * (samples.len() - 1) / (MAX_COLORBAND_STOPS - 1);
            capped.push(samples[idx]);
        }
        samples = capped;
    }
    let n = samples.len();
    let stops = samples.into_iter().enumerate().map(|(i, col)| ColorBandStop {
        pos: if n == 1 { 0.0 } else { i as f32 / (n - 1) as f32 },
        col,
    }).collect();
    ColorBand { stops }
}

/// Bresenham line walk (`BLI_rasterize` segment sampling).
pub fn rasterize_segment(from: (i32, i32), to: (i32, i32)) -> Vec<(i32, i32)> {
    let (mut x, mut y) = from;
    let dx = (to.0 - from.0).abs();
    let dy = -(to.1 - from.1).abs();
    let sx = if from.0 < to.0 { 1 } else { -1 };
    let sy = if from.1 < to.1 { 1 } else { -1 };
    let mut err = dx + dy;
    let mut points = Vec::new();
    loop {
        points.push((x, y));
        if x == to.0 && y == to.1 { break; }
        let e2 = 2 * err;
        if e2 >= dy { err += dy; x += sx; }
        if e2 <= dx { err += dx; y += sy; }
    }
    points
}

#[derive(Clone, Debug, PartialEq)]
pub enum ColorbandAction {
    CursorModalSetEyedropper,
    CursorModalRestore,
    AddModalHandler,
    ApplyBand { stops: usize },
    RestoreInitialBand,
    PropertyUpdate,
    UndoPush { name: String },
}

#[derive(Clone, Debug)]
pub struct EyedropperColorband {
    pub event_xy_last: (i32, i32),
    /// Alpha fixed at 1.0 (upstream TODO).
    pub color_buffer: Vec<[f32; 4]>,
    pub sample_start: bool,
    pub init_color_band: ColorBand,
    pub color_band: ColorBand,
    pub owner: String,
    pub prop: String,
    pub is_undo: bool,
    pub is_set: bool,
    pub actions: Vec<ColorbandAction>,
}

impl EyedropperColorband {
    /// Init from button band or context `color_ramp` pointer.
    pub fn init(band: Option<ColorBand>, owner: &str, prop: &str, is_undo: bool)
        -> Option<Self>
    {
        let band = band?;
        Some(Self { event_xy_last: (0, 0), color_buffer: Vec::new(), sample_start: false,
            init_color_band: band.clone(), color_band: band, owner: owner.into(),
            prop: prop.into(), is_undo, is_set: false, actions: Vec::new() })
    }
    pub fn sample_point(&mut self, xy: (i32, i32),
                        sampler: &dyn Fn((i32, i32)) -> Option<[f32; 3]>) {
        if let Some(col) = sampler(xy) {
            self.color_buffer.push([col[0], col[1], col[2], 1.0]);
            self.is_set = true;
        }
        self.event_xy_last = xy;
    }
    pub fn sample_segment(&mut self, xy: (i32, i32),
                          sampler: &dyn Fn((i32, i32)) -> Option<[f32; 3]>) {
        for point in rasterize_segment(self.event_xy_last, xy) {
            if let Some(col) = sampler(point) {
                self.color_buffer.push([col[0], col[1], col[2], 1.0]);
                self.is_set = true;
            }
        }
        self.event_xy_last = xy;
    }
    pub fn apply(&mut self) {
        // Always filter, avoids noise in resulting color-band.
        self.color_band = colorband_init_from_table_rgba(&self.color_buffer, true);
        self.is_set = true;
        self.actions.push(ColorbandAction::ApplyBand { stops: self.color_band.stops.len() });
        self.actions.push(ColorbandAction::PropertyUpdate);
    }
    pub fn remove_last_point(&mut self) {
        self.color_buffer.pop();
        if !self.color_buffer.is_empty() { self.apply(); }
    }
    pub fn reset(&mut self) {
        self.color_buffer.clear();
        self.sample_start = false;
        self.color_band = self.init_color_band.clone();
        self.actions.push(ColorbandAction::RestoreInitialBand);
    }
    pub fn cancel(&mut self) {
        if self.is_set {
            self.color_band = self.init_color_band.clone();
            self.actions.push(ColorbandAction::RestoreInitialBand);
        }
        self.exit();
    }
    fn exit(&mut self) {
        self.actions.push(ColorbandAction::CursorModalRestore);
    }
    pub fn invoke(&mut self, xy: (i32, i32)) -> OperatorStatus {
        self.event_xy_last = xy;
        self.actions.push(ColorbandAction::CursorModalSetEyedropper);
        self.actions.push(ColorbandAction::AddModalHandler);
        OperatorStatus::RunningModal
    }
    /// Drag-sampling modal (`EYE_MODAL_*`).
    pub fn modal(&mut self, modal_value: Option<i32>, mouse_move: bool, xy: (i32, i32),
                 sampler: &dyn Fn((i32, i32)) -> Option<[f32; 3]>) -> OperatorStatus {
        match modal_value {
            Some(1) => { self.cancel(); OperatorStatus::Cancelled }
            Some(2) => {
                self.sample_segment(xy, sampler);
                self.apply();
                self.exit();
                if self.is_undo {
                    self.actions.push(ColorbandAction::UndoPush {
                        name: "Eyedropper Colorband".into() });
                }
                OperatorStatus::Finished
            }
            Some(3) => {
                self.sample_start = true;
                self.sample_point(xy, sampler);
                self.apply();
                OperatorStatus::RunningModal
            }
            Some(4) => { self.reset(); OperatorStatus::RunningModal }
            _ if mouse_move && self.sample_start => {
                self.sample_segment(xy, sampler);
                self.apply();
                OperatorStatus::RunningModal
            }
            _ => OperatorStatus::PassThrough,
        }
    }
    /// Point-sampling modal (`EYE_MODAL_POINT_*`).
    pub fn point_modal(&mut self, modal_value: Option<i32>, xy: (i32, i32),
                       sampler: &dyn Fn((i32, i32)) -> Option<[f32; 3]>) -> OperatorStatus {
        match modal_value {
            Some(1) => { self.cancel(); OperatorStatus::Cancelled }
            Some(2) => { // SAMPLE: add one point.
                self.sample_point(xy, sampler);
                self.apply();
                OperatorStatus::RunningModal
            }
            Some(3) => { // CONFIRM
                self.apply();
                self.exit();
                if self.is_undo {
                    self.actions.push(ColorbandAction::UndoPush {
                        name: "Eyedropper Colorband (Points)".into() });
                }
                OperatorStatus::Finished
            }
            Some(4) => { self.reset(); OperatorStatus::RunningModal }
            Some(5) => { self.remove_last_point(); OperatorStatus::RunningModal }
            _ => OperatorStatus::PassThrough,
        }
    }
    pub fn exec(&mut self) -> OperatorStatus {
        self.apply();
        OperatorStatus::Finished
    }
}

pub fn eyedropper_colorband_poll(has_color_ramp: bool) -> bool { has_color_ramp }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperatorType {
    pub name: &'static str, pub idname: &'static str, pub description: &'static str,
    pub invoke: &'static str, pub modal: &'static str, pub cancel: &'static str,
    pub exec: &'static str, pub poll: &'static str, pub flag: &'static str,
}
pub fn operator_types() -> [OperatorType; 2] {
    let base = OperatorType { name: "Eyedropper Colorband",
        idname: "UI_OT_eyedropper_colorramp", description: "Sample a color band",
        invoke: "eyedropper_colorband_invoke", modal: "eyedropper_colorband_modal",
        cancel: "eyedropper_colorband_cancel", exec: "eyedropper_colorband_exec",
        poll: "eyedropper_colorband_poll",
        flag: "OPTYPE_UNDO | OPTYPE_BLOCKING | OPTYPE_INTERNAL" };
    let point = OperatorType { name: "Eyedropper Colorband (Points)",
        idname: "UI_OT_eyedropper_colorramp_point", description: "Point-sample a color band",
        modal: "eyedropper_colorband_point_modal", ..base.clone() };
    [base, point]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ramp_build_filter_and_evaluate() {
        let table: Vec<[f32; 4]> = (0..100).map(|i| {
            let v = i as f32 / 99.0; [v, v, v, 1.0] }).collect();
        let band = colorband_init_from_table_rgba(&table, true);
        assert_eq!(band.stops.len(), MAX_COLORBAND_STOPS);
        assert!((band.evaluate(0.5)[0] - 0.5).abs() < 0.05);
        assert_eq!(band.evaluate(-1.0), band.stops[0].col);
    }
    #[test]
    fn drag_and_point_modal() {
        let sampler = |xy: (i32, i32)| Some([xy.0 as f32 / 10.0, 0.0, 0.0]);
        let init = ColorBand { stops: vec![ColorBandStop { pos: 0.0, col: [0.0, 0.0, 0.0, 1.0] }] };
        let mut eye = EyedropperColorband::init(Some(init.clone()), "Mat", "color_ramp", true).unwrap();
        eye.invoke((0, 0));
        eye.modal(Some(3), false, (0, 0), &sampler);
        eye.modal(None, true, (10, 0), &sampler);
        assert!(eye.color_buffer.len() > 5);
        assert_eq!(eye.modal(Some(2), false, (10, 0), &sampler), OperatorStatus::Finished);

        let mut pts = EyedropperColorband::init(Some(init.clone()), "Mat", "color_ramp", false).unwrap();
        pts.point_modal(Some(2), (0, 0), &sampler);
        pts.point_modal(Some(2), (10, 0), &sampler);
        assert_eq!(pts.color_buffer.len(), 2);
        pts.point_modal(Some(5), (0, 0), &sampler);
        assert_eq!(pts.color_buffer.len(), 1);
        pts.point_modal(Some(1), (0, 0), &sampler);
        assert_eq!(pts.color_band, init);
        assert_eq!(operator_types()[1].idname, "UI_OT_eyedropper_colorramp_point");
    }
    #[test]
    fn segment_walk() {
        assert_eq!(rasterize_segment((0, 0), (3, 0)).len(), 4);
        assert_eq!(rasterize_segment((0, 0), (2, 2)), [(0, 0), (1, 1), (2, 2)]);
    }
}
