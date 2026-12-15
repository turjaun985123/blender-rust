//! Graph editor slider (modal factor) operators over stand-in curves.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_graph/graph_slider_ops.cc";
pub const ORIGINAL_LINES: u32 = 2534;
pub const STATUS: &str = "written-partial: modal slider UI/header, depsgraph tagging and exact Butterworth/ease segment internals omitted; factor logic over stand-ins";

pub mod optype {
    pub const REGISTER: u32 = 1 << 0;
    pub const UNDO: u32 = 1 << 1;
    pub const BLOCKING: u32 = 1 << 2;
    pub const GRAB_CURSOR_X: u32 = 1 << 3;
}
const SLIDER_FLAG: u32 = optype::REGISTER | optype::UNDO
    | optype::BLOCKING | optype::GRAB_CURSOR_X;
#[derive(Clone, Copy, Debug)]
pub struct PropDef { pub name: &'static str, pub kind: &'static str,
    pub label: &'static str, pub default: &'static str,
    pub range: (f32, f32), pub soft_range: (f32, f32) }
#[derive(Clone, Copy, Debug)]
pub struct OperatorDef { pub name: &'static str, pub idname: &'static str,
    pub description: &'static str, pub flag: u32, pub props: &'static [PropDef] }
const fn pf(name: &'static str, label: &'static str, default: &'static str,
            soft: (f32, f32)) -> PropDef {
    PropDef { name, kind: "float", label, default,
              range: (f32::NEG_INFINITY, f32::INFINITY), soft_range: soft }
}
const FACTOR: &[PropDef] = &[pf("factor", "Factor", "0", (-1.0, 1.0))];
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { name: "Decimate Keyframes", idname: "GRAPH_OT_decimate",
        description: "Simplify F-Curves by removing closely spaced keyframes",
        flag: SLIDER_FLAG,
        props: &[PropDef { name: "mode", kind: "enum", label: "Mode",
                           default: "RATIO", range: (0.0, 1.0), soft_range: (0.0, 1.0) },
                 pf("factor", "Factor", "0.333333", (0.0, 1.0)),
                 pf("remove_error_margin", "Max Error Margin", "0", (0.0, 10.0))] },
    OperatorDef { name: "Blend to Neighbor", idname: "GRAPH_OT_blend_to_neighbor",
        description: "Blend selected keyframes to their left or right neighbor",
        flag: SLIDER_FLAG, props: &[pf("factor", "Blend", "0", (-1.0, 1.0))] },
    OperatorDef { name: "Breakdown", idname: "GRAPH_OT_breakdown",
        description: "Move selected keyframes to an inbetween position relative to adjacent keys",
        flag: SLIDER_FLAG, props: FACTOR },
    OperatorDef { name: "Blend to Default Value", idname: "GRAPH_OT_blend_to_default",
        description: "Blend selected keys to their default value from their current position",
        flag: SLIDER_FLAG, props: &[pf("factor", "Factor", "0", (0.0, 1.0))] },
    OperatorDef { name: "Ease Keyframes", idname: "GRAPH_OT_ease",
        description: "Align keyframes on a ease-in or ease-out curve",
        flag: SLIDER_FLAG,
        props: &[pf("factor", "Curve Bend", "0", (-1.0, 1.0)),
                 pf("sharpness", "Sharpness", "2", (0.01, 16.0))] },
    OperatorDef { name: "Blend Offset Keyframes", idname: "GRAPH_OT_blend_offset",
        description: "Shift selected keys to the value of the neighboring keys as a block",
        flag: SLIDER_FLAG, props: &[pf("factor", "Offset Factor", "0", (-1.0, 1.0))] },
    OperatorDef { name: "Blend to Ease Keyframes", idname: "GRAPH_OT_blend_to_ease",
        description: "Blends keyframes from current state to an ease-in or ease-out curve",
        flag: SLIDER_FLAG, props: &[pf("factor", "Blend", "0", (-1.0, 1.0))] },
    OperatorDef { name: "Match Slope", idname: "GRAPH_OT_match_slope",
        description: "Blend selected keys to the slope of neighboring ones",
        flag: SLIDER_FLAG, props: FACTOR },
    OperatorDef { name: "Time Offset Keyframes", idname: "GRAPH_OT_time_offset",
        description: "Shifts the value of selected keys in time",
        flag: SLIDER_FLAG,
        props: &[pf("frame_offset", "Frame Offset", "0", (-10.0, 10.0))] },
    OperatorDef { name: "Shear Keyframes", idname: "GRAPH_OT_shear",
        description: "Shear selected keyframes values based on their frame",
        flag: SLIDER_FLAG,
        props: &[pf("factor", "Shear Factor", "0", (-1.0, 1.0)),
                 PropDef { name: "direction", kind: "enum", label: "Direction",
                           default: "FROM_LEFT", range: (1.0, 2.0),
                           soft_range: (1.0, 2.0) }] },
    OperatorDef { name: "Scale Average Keyframes", idname: "GRAPH_OT_scale_average",
        description: "Scale selected key values by their combined average",
        flag: SLIDER_FLAG, props: &[pf("factor", "Scale Factor", "1", (0.0, 2.0))] },
    OperatorDef { name: "Gaussian Smooth", idname: "GRAPH_OT_gaussian_smooth",
        description: "Smooth the curve using a Gaussian filter",
        flag: SLIDER_FLAG,
        props: &[pf("factor", "Factor", "1", (0.0, 1.0)),
                 pf("sigma", "Sigma", "0.33", (0.001, 100.0)),
                 PropDef { name: "filter_width", kind: "int",
                           label: "Filter Width", default: "6",
                           range: (1.0, 64.0), soft_range: (1.0, 32.0) }] },
    OperatorDef { name: "Butterworth Smooth", idname: "GRAPH_OT_butterworth_smooth",
        description: "Smooth an F-Curve while maintaining the general shape of the curve",
        flag: SLIDER_FLAG,
        props: &[pf("cutoff_frequency", "Frequency Cutoff (Hz)", "3", (0.0, 100.0)),
                 PropDef { name: "filter_order", kind: "int", label: "Filter Order",
                           default: "4", range: (1.0, 32.0), soft_range: (1.0, 16.0) },
                 PropDef { name: "samples_per_frame", kind: "int",
                           label: "Samples per Frame", default: "1",
                           range: (1.0, 64.0), soft_range: (1.0, 16.0) },
                 pf("blend", "Blend", "1", (0.0, 1.0)),
                 PropDef { name: "blend_in_out", kind: "int", label: "Blend In/Out",
                           default: "1", range: (0.0, f32::INFINITY),
                           soft_range: (0.0, 128.0) }] },
    OperatorDef { name: "Push Pull Keyframes", idname: "GRAPH_OT_push_pull",
        description: "Exaggerate or minimize the value of the selected keys",
        flag: SLIDER_FLAG, props: &[pf("factor", "Factor", "1", (0.0, 2.0))] },
    OperatorDef { name: "Scale from Neighbor", idname: "GRAPH_OT_scale_from_neighbor",
        description: "Scale selected keyframes values from a neighboring key",
        flag: SLIDER_FLAG,
        props: &[pf("factor", "Factor", "0", (-1.0, 1.0)),
                 PropDef { name: "anchor", kind: "enum", label: "Reference Key",
                           default: "LEFT", range: (0.0, 1.0),
                           soft_range: (0.0, 1.0) }] },
];

#[derive(Clone, Copy, Debug, Default)]
pub struct Key {
    pub frame: f32, pub value: f32,
    pub left: [f32; 2], pub right: [f32; 2], pub selected: bool,
}
impl Key {
    pub fn new(frame: f32, value: f32, selected: bool) -> Self {
        Self { frame, value, left: [frame - 1.0, value],
               right: [frame + 1.0, value], selected }
    }
    fn shift_value(&mut self, delta: f32) {
        self.value += delta; self.left[1] += delta; self.right[1] += delta;
    }
}
#[derive(Clone, Debug, Default)]
pub struct FCurve {
    pub keys: Vec<Key>, pub visible: bool, pub editable: bool,
    pub default_value: f32,
}
impl FCurve {
    pub fn new(keys: Vec<Key>) -> Self {
        Self { keys, visible: true, editable: true, default_value: 0.0 }
    }
    pub fn eval_linear(&self, frame: f32) -> f32 {
        if self.keys.is_empty() { return 0.0; }
        if frame <= self.keys[0].frame { return self.keys[0].value; }
        for w in self.keys.windows(2) {
            if frame <= w[1].frame {
                let t = (frame - w[0].frame) / (w[1].frame - w[0].frame).max(1e-6);
                return w[0].value + t * (w[1].value - w[0].value);
            }
        }
        self.keys.last().unwrap().value
    }
}

/// Contiguous selected run plus its unselected neighbours.
#[derive(Clone, Copy, Debug)]
pub struct Segment { pub start: usize, pub end: usize,
                     pub left: Option<usize>, pub right: Option<usize> }
pub fn segments(fcu: &FCurve) -> Vec<Segment> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < fcu.keys.len() {
        if fcu.keys[i].selected {
            let start = i;
            while i < fcu.keys.len() && fcu.keys[i].selected { i += 1; }
            out.push(Segment { start, end: i - 1,
                left: start.checked_sub(1),
                right: if i < fcu.keys.len() { Some(i) } else { None } });
        } else { i += 1; }
    }
    out
}

/// Snapshot/restore used by modal updates (reset then re-apply factor).
#[derive(Clone, Debug)]
pub struct BeztCopyData { pub original: Vec<Vec<Key>> }
pub fn store_original_bezt_arrays(curves: &[FCurve]) -> BeztCopyData {
    BeztCopyData { original: curves.iter().map(|c| c.keys.clone()).collect() }
}
pub fn reset_bezts(curves: &mut [FCurve], data: &BeztCopyData) {
    for (fcu, keys) in curves.iter_mut().zip(&data.original) {
        fcu.keys.clone_from(keys);
    }
}

/// Modal slider state.
#[derive(Clone, Debug)]
pub struct GraphSliderOp {
    pub factor: f32, pub remembered_factor: f32,
    pub factor_bounds: (f32, f32), pub allow_overshoot: (bool, bool),
    pub original: BeztCopyData, pub header: String,
}
impl GraphSliderOp {
    pub fn invoke(curves: &[FCurve], bounds: (f32, f32)) -> Self {
        Self { factor: 0.0, remembered_factor: 0.0, factor_bounds: bounds,
               allow_overshoot: (true, true),
               original: store_original_bezt_arrays(curves), header: String::new() }
    }
    pub fn slider_factor_get_and_remember(&mut self, factor: f32) -> f32 {
        let mut f = factor;
        if !self.allow_overshoot.0 { f = f.max(self.factor_bounds.0); }
        if !self.allow_overshoot.1 { f = f.min(self.factor_bounds.1); }
        self.factor = f;
        self.remembered_factor = f;
        f
    }
    /// Modal update: reset to originals, then apply `apply(factor)`.
    pub fn modal_update(&mut self, curves: &mut [FCurve], factor: f32,
                        apply: &dyn Fn(&mut [FCurve], f32)) {
        let f = self.slider_factor_get_and_remember(factor);
        reset_bezts(curves, &self.original);
        apply(curves, f);
        self.header = format!("Factor: {f:.3}");
    }
    pub fn exit(&mut self, curves: &mut [FCurve], cancel: bool) {
        if cancel { reset_bezts(curves, &self.original); }
    }
}
pub fn common_draw_status_header(op: &GraphSliderOp) -> String {
    op.header.clone()
}

fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }

#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i32)]
pub enum DecimateMode { Ratio = 0, Error = 1 }
pub fn decimate_poll_property(mode: DecimateMode, prop: &str) -> bool {
    match prop {
        "factor" => mode == DecimateMode::Ratio,
        "remove_error_margin" => mode == DecimateMode::Error,
        _ => true,
    }
}
pub fn decimate_get_description(mode: DecimateMode) -> &'static str {
    match mode {
        DecimateMode::Ratio => "Remove a ratio of keyframes",
        DecimateMode::Error => "Remove keyframes within an error margin",
    }
}

/// Ratio mode removes evenly spaced selected keys; error mode removes a
/// selected key when linear interpolation between neighbours stays within
/// the margin. Endpoints of each segment are kept.
pub fn decimate_graph_keys(curves: &mut [FCurve], mode: DecimateMode,
                           factor: f32, error_margin: f32) -> usize {
    let mut removed = 0;
    for fcu in curves.iter_mut() {
        if !fcu.visible || !fcu.editable { continue; }
        let mut keep = vec![true; fcu.keys.len()];
        for seg in segments(fcu) {
            let n = seg.end - seg.start + 1;
            if n <= 2 { continue; }
            match mode {
                DecimateMode::Ratio => {
                    let target = ((n as f32) * factor.clamp(0.0, 1.0)).round() as usize;
                    let interior = n - 2;
                    let remove_n = target.min(interior);
                    for j in 0..remove_n {
                        let idx = seg.start + 1
                            + (j * interior) / remove_n.max(1);
                        if idx < seg.end { keep[idx] = false; }
                    }
                }
                DecimateMode::Error => {
                    let mut anchor = seg.start;
                    for i in seg.start + 1..seg.end {
                        let a = fcu.keys[anchor];
                        let b = fcu.keys[i + 1];
                        let t = (fcu.keys[i].frame - a.frame)
                            / (b.frame - a.frame).max(1e-6);
                        let approx = lerp(a.value, b.value, t);
                        if (approx - fcu.keys[i].value).abs() <= error_margin {
                            keep[i] = false;
                        } else {
                            anchor = i;
                        }
                    }
                }
            }
        }
        let before = fcu.keys.len();
        let mut idx = 0;
        fcu.keys.retain(|_| { let k = keep[idx]; idx += 1; k });
        removed += before - fcu.keys.len();
    }
    removed
}

pub fn blend_to_neighbor_graph_keys(curves: &mut [FCurve], factor: f32) {
    for fcu in curves.iter_mut() {
        for seg in segments(fcu) {
            // factor -1: fully left neighbour value; +1: right neighbour.
            let target = if factor < 0.0 {
                seg.left.map(|i| fcu.keys[i].value)
            } else {
                seg.right.map(|i| fcu.keys[i].value)
            };
            if let Some(target) = target {
                for i in seg.start..=seg.end {
                    let old = fcu.keys[i].value;
                    fcu.keys[i].shift_value(lerp(old, target, factor.abs()) - old);
                }
            }
        }
    }
}

pub fn breakdown_graph_keys(curves: &mut [FCurve], factor: f32) {
    // factor -1..1 maps to 0..1 between neighbour values by frame position.
    let t = (factor + 1.0) / 2.0;
    for fcu in curves.iter_mut() {
        for seg in segments(fcu) {
            if let (Some(l), Some(r)) = (seg.left, seg.right) {
                let (lv, rv) = (fcu.keys[l].value, fcu.keys[r].value);
                let (lf, rf) = (fcu.keys[l].frame, fcu.keys[r].frame);
                for i in seg.start..=seg.end {
                    let pos = (fcu.keys[i].frame - lf) / (rf - lf).max(1e-6);
                    let straight = lerp(lv, rv, pos);
                    let biased = lerp(lv, rv, t);
                    let old = fcu.keys[i].value;
                    fcu.keys[i].shift_value(lerp(straight, biased, pos) - old);
                }
            }
        }
    }
}

pub fn blend_to_default_graph_keys(curves: &mut [FCurve], factor: f32) {
    for fcu in curves.iter_mut() {
        let default = fcu.default_value;
        for key in fcu.keys.iter_mut().filter(|k| k.selected) {
            let old = key.value;
            key.shift_value(lerp(old, default, factor) - old);
        }
    }
}

fn ease_curve(t: f32, factor: f32, sharpness: f32) -> f32 {
    // Blend linear t toward ease-in (factor>0) or ease-out (factor<0).
    let powered = t.powf(sharpness.max(0.001));
    let eased = if factor >= 0.0 { powered } else { 1.0 - (1.0 - t).powf(sharpness.max(0.001)) };
    lerp(t, eased, factor.abs().clamp(0.0, 1.0))
}
pub fn ease_graph_keys(curves: &mut [FCurve], factor: f32, sharpness: f32) {
    for fcu in curves.iter_mut() {
        for seg in segments(fcu) {
            if let (Some(l), Some(r)) = (seg.left, seg.right) {
                let (lv, rv) = (fcu.keys[l].value, fcu.keys[r].value);
                let (lf, rf) = (fcu.keys[l].frame, fcu.keys[r].frame);
                for i in seg.start..=seg.end {
                    let pos = (fcu.keys[i].frame - lf) / (rf - lf).max(1e-6);
                    let old = fcu.keys[i].value;
                    fcu.keys[i].shift_value(
                        lerp(lv, rv, ease_curve(pos, factor, sharpness)) - old);
                }
            }
        }
    }
}
pub fn blend_to_ease_graph_keys(curves: &mut [FCurve], factor: f32) {
    // Blend current values toward an ease shape whose bend is the sign.
    let bend = factor.signum();
    let amount = factor.abs().clamp(0.0, 1.0);
    for fcu in curves.iter_mut() {
        for seg in segments(fcu) {
            if let (Some(l), Some(r)) = (seg.left, seg.right) {
                let (lv, rv) = (fcu.keys[l].value, fcu.keys[r].value);
                let (lf, rf) = (fcu.keys[l].frame, fcu.keys[r].frame);
                for i in seg.start..=seg.end {
                    let pos = (fcu.keys[i].frame - lf) / (rf - lf).max(1e-6);
                    let target = lerp(lv, rv, ease_curve(pos, bend, 2.0));
                    let old = fcu.keys[i].value;
                    fcu.keys[i].shift_value(lerp(old, target, amount) - old);
                }
            }
        }
    }
}
pub fn blend_offset_graph_keys(curves: &mut [FCurve], factor: f32) {
    for fcu in curves.iter_mut() {
        for seg in segments(fcu) {
            let (Some(l), Some(r)) = (seg.left, seg.right) else { continue };
            let offset = if factor < 0.0 {
                fcu.keys[l].value - fcu.keys[seg.start].value
            } else {
                fcu.keys[r].value - fcu.keys[seg.end].value
            };
            for i in seg.start..=seg.end {
                fcu.keys[i].shift_value(offset * factor.abs());
            }
        }
    }
}
pub fn match_slope_graph_keys(curves: &mut [FCurve], factor: f32) {
    for fcu in curves.iter_mut() {
        for seg in segments(fcu) {
            let slope = if factor < 0.0 {
                match (seg.left, seg.left.and_then(|l| l.checked_sub(1))) {
                    (Some(l), Some(ll)) => (fcu.keys[l].value - fcu.keys[ll].value)
                        / (fcu.keys[l].frame - fcu.keys[ll].frame).max(1e-6),
                    _ => continue,
                }
            } else {
                match (seg.right, seg.right.and_then(|r| {
                    if r + 1 < fcu.keys.len() { Some(r + 1) } else { None }
                })) {
                    (Some(r), Some(rr)) => (fcu.keys[rr].value - fcu.keys[r].value)
                        / (fcu.keys[rr].frame - fcu.keys[r].frame).max(1e-6),
                    _ => continue,
                }
            };
            let anchor = if factor < 0.0 { seg.left.unwrap() } else { seg.right.unwrap() };
            let (af, av) = (fcu.keys[anchor].frame, fcu.keys[anchor].value);
            for i in seg.start..=seg.end {
                let target = av + slope * (fcu.keys[i].frame - af);
                let old = fcu.keys[i].value;
                fcu.keys[i].shift_value(lerp(old, target, factor.abs()) - old);
            }
        }
    }
}
pub fn time_offset_graph_keys(curves: &mut [FCurve], frame_offset: f32) {
    for fcu in curves.iter_mut() {
        let original = fcu.clone();
        for key in fcu.keys.iter_mut().filter(|k| k.selected) {
            let new_value = original.eval_linear(key.frame + frame_offset);
            let old = key.value;
            key.shift_value(new_value - old);
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i32)]
pub enum ShearDirection { FromLeft = 1, FromRight = 2 }
pub fn shear_graph_keys(curves: &mut [FCurve], factor: f32,
                        direction: ShearDirection) {
    for fcu in curves.iter_mut() {
        for seg in segments(fcu) {
            let anchor_frame = match direction {
                ShearDirection::FromLeft => seg.left.map(|i| fcu.keys[i].frame)
                    .unwrap_or(fcu.keys[seg.start].frame),
                ShearDirection::FromRight => seg.right.map(|i| fcu.keys[i].frame)
                    .unwrap_or(fcu.keys[seg.end].frame),
            };
            let span = (fcu.keys[seg.end].frame - fcu.keys[seg.start].frame)
                .abs().max(1.0);
            for i in seg.start..=seg.end {
                let dist = (fcu.keys[i].frame - anchor_frame) / span;
                fcu.keys[i].shift_value(factor * dist);
            }
        }
    }
}
pub fn scale_average_graph_keys(curves: &mut [FCurve], factor: f32) {
    let mut sum = 0.0f32;
    let mut count = 0usize;
    for fcu in curves.iter() {
        for key in fcu.keys.iter().filter(|k| k.selected) {
            sum += key.value; count += 1;
        }
    }
    if count == 0 { return; }
    let average = sum / count as f32;
    for fcu in curves.iter_mut() {
        for key in fcu.keys.iter_mut().filter(|k| k.selected) {
            let old = key.value;
            key.shift_value(average + (old - average) * factor - old);
        }
    }
}
pub fn push_pull_graph_keys(curves: &mut [FCurve], factor: f32) {
    for fcu in curves.iter_mut() {
        for seg in segments(fcu) {
            let reference = match (seg.left, seg.right) {
                (Some(l), Some(r)) => (fcu.keys[l].value + fcu.keys[r].value) / 2.0,
                (Some(l), None) => fcu.keys[l].value,
                (None, Some(r)) => fcu.keys[r].value,
                (None, None) => continue,
            };
            for i in seg.start..=seg.end {
                let old = fcu.keys[i].value;
                fcu.keys[i].shift_value(reference + (old - reference) * factor - old);
            }
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegmentAnchor { Left, Right }
pub fn scale_from_neighbor_graph_keys(curves: &mut [FCurve], factor: f32,
                                      anchor: SegmentAnchor) {
    for fcu in curves.iter_mut() {
        for seg in segments(fcu) {
            let reference = match anchor {
                SegmentAnchor::Left => seg.left.map(|i| fcu.keys[i].value),
                SegmentAnchor::Right => seg.right.map(|i| fcu.keys[i].value),
            };
            if let Some(reference) = reference {
                let scale = 1.0 + factor;
                for i in seg.start..=seg.end {
                    let old = fcu.keys[i].value;
                    fcu.keys[i].shift_value(
                        reference + (old - reference) * scale - old);
                }
            }
        }
    }
}

pub fn gaussian_smooth_graph_keys(curves: &mut [FCurve], factor: f32,
                                  sigma: f32, filter_width: i32) {
    let width = filter_width.clamp(1, 64);
    for fcu in curves.iter_mut() {
        let original: Vec<f32> = fcu.keys.iter().map(|k| k.value).collect();
        for i in 0..fcu.keys.len() {
            if !fcu.keys[i].selected { continue; }
            let mut sum = 0.0f32;
            let mut weight_sum = 0.0f32;
            for j in 0..fcu.keys.len() {
                let d = (fcu.keys[j].frame - fcu.keys[i].frame).abs();
                if d > width as f32 { continue; }
                let w = (-(d * d) / (2.0 * sigma.max(0.001).powi(2))).exp();
                sum += original[j] * w;
                weight_sum += w;
            }
            if weight_sum > 0.0 {
                let old = fcu.keys[i].value;
                fcu.keys[i].shift_value(lerp(old, sum / weight_sum, factor) - old);
            }
        }
    }
}

/// Butterworth-style low-pass approximated by repeated moving average
/// (order passes), blended with in/out ramps. Exact IIR omitted.
pub fn butterworth_smooth_graph_keys(curves: &mut [FCurve],
                                     cutoff_frequency: f32, filter_order: i32,
                                     blend: f32, blend_in_out: i32) {
    let _ = cutoff_frequency;
    for fcu in curves.iter_mut() {
        let mut values: Vec<f32> = fcu.keys.iter().map(|k| k.value).collect();
        for _ in 0..filter_order.clamp(1, 32) {
            let prev = values.clone();
            for i in 0..values.len() {
                let a = prev[i.saturating_sub(1)];
                let b = prev[i];
                let c = prev[(i + 1).min(prev.len().saturating_sub(1))];
                values[i] = (a + 2.0 * b + c) / 4.0;
            }
        }
        let n = fcu.keys.len();
        for i in 0..n {
            if !fcu.keys[i].selected { continue; }
            let ramp = if blend_in_out > 0 {
                let edge = i.min(n - 1 - i) as f32;
                (edge / blend_in_out as f32).clamp(0.0, 1.0)
            } else { 1.0 };
            let old = fcu.keys[i].value;
            fcu.keys[i].shift_value(lerp(old, values[i], blend * ramp) - old);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn curve() -> Vec<FCurve> {
        vec![FCurve::new(vec![
            Key::new(0.0, 0.0, false), Key::new(5.0, 1.0, true),
            Key::new(10.0, 0.0, true), Key::new(15.0, 1.0, true),
            Key::new(20.0, 2.0, false)])]
    }
    #[test] fn decimate_modes() {
        let mut c = curve();
        assert!(decimate_poll_property(DecimateMode::Ratio, "factor"));
        assert!(!decimate_poll_property(DecimateMode::Ratio, "remove_error_margin"));
        let removed = decimate_graph_keys(&mut c, DecimateMode::Error, 0.0, 10.0);
        assert_eq!(removed, 1);
        let mut c = curve();
        decimate_graph_keys(&mut c, DecimateMode::Ratio, 1.0, 0.0);
        assert_eq!(c[0].keys.len(), 4);
    }
    #[test] fn blend_breakdown_default() {
        let mut c = curve();
        blend_to_neighbor_graph_keys(&mut c, 1.0);
        assert_eq!(c[0].keys[1].value, 2.0);
        let mut c = curve();
        breakdown_graph_keys(&mut c, -1.0);
        assert!(c[0].keys[2].value < 1.0);
        let mut c = curve();
        c[0].default_value = 0.5;
        blend_to_default_graph_keys(&mut c, 1.0);
        assert_eq!(c[0].keys[1].value, 0.5);
    }
    #[test] fn scale_push_shear_time() {
        let mut c = curve();
        scale_average_graph_keys(&mut c, 0.0);
        assert!(c[0].keys[1..4].iter().all(|k| (k.value - 2.0 / 3.0).abs() < 1e-5));
        let mut c = curve();
        push_pull_graph_keys(&mut c, 0.0);
        assert_eq!(c[0].keys[2].value, 1.0);
        let mut c = curve();
        shear_graph_keys(&mut c, 1.0, ShearDirection::FromLeft);
        assert!(c[0].keys[3].value > c[0].keys[1].value);
        let mut c = curve();
        time_offset_graph_keys(&mut c, 5.0);
        assert_eq!(c[0].keys[1].value, 0.0);
    }
    #[test] fn smooth_and_modal() {
        let mut c = curve();
        gaussian_smooth_graph_keys(&mut c, 1.0, 5.0, 6);
        assert!(c[0].keys[2].value > 0.0);
        let mut c = curve();
        butterworth_smooth_graph_keys(&mut c, 3.0, 4, 1.0, 1);
        assert!(c[0].keys[2].value > 0.0);
        let mut c = curve();
        let mut op = GraphSliderOp::invoke(&c, (-1.0, 1.0));
        op.allow_overshoot = (false, false);
        op.modal_update(&mut c, 5.0, &|curves, f| {
            blend_to_neighbor_graph_keys(curves, f)
        });
        assert_eq!(op.factor, 1.0);
        op.exit(&mut c, true);
        assert_eq!(c[0].keys[1].value, 1.0);
    }
    #[test] fn ease_offset_slope_anchor() {
        let mut c = curve();
        ease_graph_keys(&mut c, 1.0, 2.0);
        assert!(c[0].keys[1].value < 0.5);
        let mut c = curve();
        blend_offset_graph_keys(&mut c, -1.0);
        assert_eq!(c[0].keys[1].value, 0.0);
        let mut c = curve();
        scale_from_neighbor_graph_keys(&mut c, -1.0, SegmentAnchor::Left);
        assert_eq!(c[0].keys[2].value, 0.0);
    }
}
