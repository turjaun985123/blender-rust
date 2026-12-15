//! General keyframe / F-Curve segment editing: duplicate, clean, blend,
//! smooth (Gaussian + Butterworth), ease, shear, push/pull, breakdown,
//! decimate, and the multi-slot copy/paste buffer with RNA-path matching.
//! RNA slot resolution, depsgraph tagging and notifiers are recorded
//! as [`AnimAction`]s instead of executed.

pub const ORIGINAL_PATH: &str = "source/blender/editors/animation/keyframes_general.cc";
pub const ORIGINAL_LINES: u32 = 2269;
pub const STATUS: &str = "written-partial: RNA slot/property resolution, depsgraph tagging and notifier emission recorded as actions; Butterworth coefficients via standard bilinear design";

use std::collections::{BTreeMap, BTreeSet};

pub mod bezt_flag {
    pub const SELECTED: u32 = 1 << 0;
    pub const HANDLE1_SELECT: u32 = 1 << 1;
    pub const HANDLE2_SELECT: u32 = 1 << 2;
}
pub mod fcurve_flag {
    pub const SELECTED: u32 = 1 << 0;
    pub const PROTECTED: u32 = 1 << 1;
    pub const LOCKED: u32 = 1 << 2;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleType { Free, Aligned, Vector, Auto, AutoClamped }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interpolation { Constant, Linear, Bezier }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BezTriple {
    pub handle_left: [f32; 2],
    pub key: [f32; 2],
    pub handle_right: [f32; 2],
    pub flag: u32,
    pub handle_type: HandleType,
    pub interpolation: Interpolation,
}
impl BezTriple {
    pub fn new(frame: f32, value: f32) -> Self {
        Self { handle_left: [frame - 1.0, value], key: [frame, value],
               handle_right: [frame + 1.0, value], flag: 0,
               handle_type: HandleType::AutoClamped, interpolation: Interpolation::Bezier }
    }
    pub fn selected(&self) -> bool { self.flag & bezt_flag::SELECTED != 0 }
    pub fn set_selected(&mut self, sel: bool) {
        if sel { self.flag |= bezt_flag::SELECTED; } else { self.flag &= !bezt_flag::SELECTED; }
    }
    pub fn offset_value(&mut self, d: f32) {
        self.handle_left[1] += d; self.key[1] += d; self.handle_right[1] += d;
    }
    pub fn offset_frame(&mut self, d: f32) {
        self.handle_left[0] += d; self.key[0] += d; self.handle_right[0] += d;
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FCurve {
    pub rna_path: String,
    pub array_index: i32,
    pub flag: u32,
    pub keys: Vec<BezTriple>,
    pub default_value: f32,
}
impl FCurve {
    pub fn new(rna_path: &str, array_index: i32) -> Self {
        Self { rna_path: rna_path.into(), array_index, flag: 0, keys: Vec::new(), default_value: 0.0 }
    }
    pub fn is_protected(&self) -> bool {
        self.flag & (fcurve_flag::PROTECTED | fcurve_flag::LOCKED) != 0
    }
    pub fn sort_keys(&mut self) {
        self.keys.sort_by(|a, b| a.key[0].partial_cmp(&b.key[0]).unwrap_or(std::cmp::Ordering::Equal));
    }
    pub fn evaluate(&self, frame: f32) -> f32 {
        if self.keys.is_empty() { return self.default_value; }
        if frame <= self.keys[0].key[0] { return self.keys[0].key[1]; }
        let last = self.keys[self.keys.len() - 1];
        if frame >= last.key[0] { return last.key[1]; }
        let i = self.keys.windows(2)
            .position(|w| frame >= w[0].key[0] && frame <= w[1].key[0]).unwrap_or(0);
        let (a, b) = (self.keys[i], self.keys[i + 1]);
        match a.interpolation {
            Interpolation::Constant => a.key[1],
            Interpolation::Linear => {
                let span = b.key[0] - a.key[0];
                if span.abs() < f32::EPSILON { b.key[1] }
                else { a.key[1] + (b.key[1] - a.key[1]) * (frame - a.key[0]) / span }
            }
            Interpolation::Bezier => {
                let (mut lo, mut hi) = (0.0f32, 1.0f32);
                for _ in 0..32 {
                    let t = 0.5 * (lo + hi);
                    if cubic(a.key[0], a.handle_right[0], b.handle_left[0], b.key[0], t) < frame {
                        lo = t;
                    } else { hi = t; }
                }
                cubic(a.key[1], a.handle_right[1], b.handle_left[1], b.key[1], 0.5 * (lo + hi))
            }
        }
    }
}
fn cubic(p0: f32, p1: f32, p2: f32, p3: f32, t: f32) -> f32 {
    let u = 1.0 - t;
    u*u*u*p0 + 3.0*u*u*t*p1 + 3.0*u*t*t*p2 + t*t*t*p3
}

#[derive(Clone, Debug, PartialEq)]
pub enum AnimAction {
    TagDepsgraph { rna_path: String },
    NotifyKeyframesChanged,
    RecalculateHandles { rna_path: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Segment { pub start: usize, pub end: usize }
impl Segment {
    pub fn len(&self) -> usize { self.end - self.start }
    pub fn is_empty(&self) -> bool { self.start >= self.end }
}

pub fn find_fcurve_segments(fcurve: &FCurve) -> Vec<Segment> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < fcurve.keys.len() {
        if fcurve.keys[i].selected() {
            let start = i;
            while i < fcurve.keys.len() && fcurve.keys[i].selected() { i += 1; }
            out.push(Segment { start, end: i });
        } else { i += 1; }
    }
    out
}
pub fn find_fcurve_segment(fcurve: &FCurve) -> Option<Segment> {
    find_fcurve_segments(fcurve).into_iter().next()
}
pub fn segment_neighbor(fcurve: &FCurve, seg: Segment, before: bool) -> Option<[f32; 2]> {
    if before { seg.start.checked_sub(1).map(|i| fcurve.keys[i].key) }
    else { fcurve.keys.get(seg.end).map(|k| k.key) }
}
pub fn fcurve_segment_start_get(fcurve: &FCurve, seg: Segment) -> Option<[f32; 2]> {
    segment_neighbor(fcurve, seg, true).or_else(|| fcurve.keys.get(seg.start).map(|k| k.key))
}
pub fn fcurve_segment_end_get(fcurve: &FCurve, seg: Segment) -> Option<[f32; 2]> {
    segment_neighbor(fcurve, seg, false)
        .or_else(|| seg.end.checked_sub(1).and_then(|i| fcurve.keys.get(i)).map(|k| k.key))
}

pub fn duplicate_fcurve_keys(fcurve: &mut FCurve, frame_offset: f32) -> usize {
    if fcurve.is_protected() { return 0; }
    let mut copies: Vec<BezTriple> = fcurve.keys.iter().filter(|k| k.selected())
        .map(|k| { let mut c = *k; c.offset_frame(frame_offset); c }).collect();
    let n = copies.len();
    for k in &mut fcurve.keys { k.set_selected(false); }
    fcurve.keys.append(&mut copies);
    fcurve.sort_keys();
    n
}

pub fn clean_fcurve(fcurve: &mut FCurve, threshold: f32, only_selected: bool) -> usize {
    if fcurve.keys.len() < 3 || fcurve.is_protected() { return 0; }
    let mut keep = vec![true; fcurve.keys.len()];
    for i in 1..fcurve.keys.len() - 1 {
        if only_selected && !fcurve.keys[i].selected() { continue; }
        let (a, b, c) = (fcurve.keys[i-1].key, fcurve.keys[i].key, fcurve.keys[i+1].key);
        let span = c[0] - a[0];
        let expected = if span.abs() < f32::EPSILON { a[1] }
            else { a[1] + (c[1] - a[1]) * (b[0] - a[0]) / span };
        if (b[1] - expected).abs() <= threshold { keep[i] = false; }
    }
    let before = fcurve.keys.len();
    let mut idx = 0;
    fcurve.keys.retain(|_| { let k = keep[idx]; idx += 1; k });
    before - fcurve.keys.len()
}

fn blend_segment(fcurve: &mut FCurve, seg: Segment, factor: f32, target: impl Fn(f32) -> f32) {
    let f = factor.clamp(0.0, 1.0);
    for i in seg.start..seg.end.min(fcurve.keys.len()) {
        let frame = fcurve.keys[i].key[0];
        let delta = (target(frame) - fcurve.keys[i].key[1]) * f;
        fcurve.keys[i].offset_value(delta);
    }
}
fn neighbour_line(a: [f32; 2], b: [f32; 2]) -> impl Fn(f32) -> f32 {
    move |frame| {
        let span = b[0] - a[0];
        if span.abs() < f32::EPSILON { a[1] } else { a[1] + (b[1] - a[1]) * (frame - a[0]) / span }
    }
}
pub fn blend_to_neighbor_fcurve_segment(fcurve: &mut FCurve, seg: Segment, factor: f32) {
    let (Some(a), Some(b)) = (fcurve_segment_start_get(fcurve, seg),
                              fcurve_segment_end_get(fcurve, seg)) else { return };
    blend_segment(fcurve, seg, factor, neighbour_line(a, b));
}
pub fn blend_to_default_fcurve(fcurve: &mut FCurve, factor: f32) {
    let default = fcurve.default_value;
    for seg in find_fcurve_segments(fcurve) {
        blend_segment(fcurve, seg, factor, |_| default);
    }
}
pub fn scale_average_fcurve_segment(fcurve: &mut FCurve, seg: Segment, factor: f32) {
    if seg.is_empty() { return; }
    let mean = fcurve.keys[seg.start..seg.end].iter().map(|k| k.key[1]).sum::<f32>()
        / seg.len() as f32;
    for i in seg.start..seg.end {
        let d = (fcurve.keys[i].key[1] - mean) * (factor - 1.0);
        fcurve.keys[i].offset_value(d);
    }
}
pub fn blend_offset_fcurve_segment(fcurve: &mut FCurve, seg: Segment, offset: f32, factor: f32) {
    for i in seg.start..seg.end.min(fcurve.keys.len()) {
        fcurve.keys[i].offset_value(offset * factor.clamp(0.0, 1.0));
    }
}
pub fn shear_fcurve_segment(fcurve: &mut FCurve, seg: Segment, slope: f32) {
    let Some(first) = fcurve.keys.get(seg.start) else { return };
    let origin = first.key[0];
    for i in seg.start..seg.end.min(fcurve.keys.len()) {
        let d = (fcurve.keys[i].key[0] - origin) * slope;
        fcurve.keys[i].offset_value(d);
    }
}
pub fn push_pull_fcurve_segment(fcurve: &mut FCurve, seg: Segment, factor: f32) {
    let (Some(a), Some(b)) = (fcurve_segment_start_get(fcurve, seg),
                              fcurve_segment_end_get(fcurve, seg)) else { return };
    let line = neighbour_line(a, b);
    for i in seg.start..seg.end.min(fcurve.keys.len()) {
        let d = (fcurve.keys[i].key[1] - line(fcurve.keys[i].key[0])) * (factor - 1.0);
        fcurve.keys[i].offset_value(d);
    }
}
pub fn time_offset_fcurve_segment(fcurve: &mut FCurve, seg: Segment, offset: f32) {
    if seg.is_empty() { return; }
    let mut clamped = offset;
    if let Some(prev) = segment_neighbor(fcurve, seg, true) {
        clamped = clamped.max(prev[0] - fcurve.keys[seg.start].key[0] + 0.001);
    }
    if let Some(next) = segment_neighbor(fcurve, seg, false) {
        clamped = clamped.min(next[0] - fcurve.keys[seg.end - 1].key[0] - 0.001);
    }
    for i in seg.start..seg.end { fcurve.keys[i].offset_frame(clamped); }
}
pub fn breakdown_fcurve_segment(fcurve: &mut FCurve, seg: Segment, factor: f32) {
    blend_to_neighbor_fcurve_segment(fcurve, seg, factor.clamp(0.0, 1.0));
}
pub fn match_slope_fcurve_segment(fcurve: &mut FCurve, seg: Segment) {
    let (Some(a), Some(b)) = (segment_neighbor(fcurve, seg, true),
                              segment_neighbor(fcurve, seg, false)) else { return };
    if seg.len() < 2 || (b[0] - a[0]).abs() < f32::EPSILON { return; }
    let slope = (b[1] - a[1]) / (b[0] - a[0]);
    let first = fcurve.keys[seg.start].key;
    for i in seg.start + 1..seg.end {
        let target = first[1] + slope * (fcurve.keys[i].key[0] - first[0]);
        let d = target - fcurve.keys[i].key[1];
        fcurve.keys[i].offset_value(d);
    }
}
pub fn scale_from_fcurve_segment_neighbor(fcurve: &mut FCurve, seg: Segment, factor: f32) {
    let Some(next) = segment_neighbor(fcurve, seg, false) else { return };
    if seg.is_empty() { return; }
    let first = fcurve.keys[seg.start].key[1];
    let span = next[1] - first;
    if span.abs() < f32::EPSILON { return; }
    for i in seg.start..seg.end {
        let rel = (fcurve.keys[i].key[1] - first) / span;
        let d = first + rel * span * factor - fcurve.keys[i].key[1];
        fcurve.keys[i].offset_value(d);
    }
}

pub fn ease_sigmoid_function(x: f32) -> f32 { 1.0 / (1.0 + (-x).exp()) }
pub fn s_curve(t: f32) -> f32 { let t = t.clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
pub fn ease_fcurve_segment(fcurve: &mut FCurve, seg: Segment, factor: f32) {
    blend_to_ease_fcurve_segment(fcurve, seg, factor);
}
pub fn blend_to_ease_fcurve_segment(fcurve: &mut FCurve, seg: Segment, factor: f32) {
    let (Some(a), Some(b)) = (fcurve_segment_start_get(fcurve, seg),
                              fcurve_segment_end_get(fcurve, seg)) else { return };
    blend_segment(fcurve, seg, factor, |frame| {
        let span = b[0] - a[0];
        let t = if span.abs() < f32::EPSILON { 0.0 } else { (frame - a[0]) / span };
        a[1] + (b[1] - a[1]) * s_curve(t)
    });
}

pub fn gauss_kernel(radius: usize, sigma: f32) -> Vec<f32> {
    if radius == 0 || sigma <= 0.0 { return vec![1.0]; }
    let mut kernel: Vec<f32> = (0..=2 * radius).map(|i| {
        let x = i as f32 - radius as f32;
        (-(x * x) / (2.0 * sigma * sigma)).exp()
    }).collect();
    let sum: f32 = kernel.iter().sum();
    for v in &mut kernel { *v /= sum; }
    kernel
}
pub fn smooth_fcurve_segment(fcurve: &mut FCurve, seg: Segment, factor: f32) {
    let values: Vec<f32> = fcurve.keys.iter().map(|k| k.key[1]).collect();
    if values.is_empty() { return; }
    let kernel = gauss_kernel(2, 1.0);
    for i in seg.start..seg.end.min(values.len()) {
        let mut acc = 0.0;
        for (j, w) in kernel.iter().enumerate() {
            let idx = (i as isize + j as isize - 2).clamp(0, values.len() as isize - 1) as usize;
            acc += values[idx] * w;
        }
        let d = (acc - values[i]) * factor.clamp(0.0, 1.0);
        fcurve.keys[i].offset_value(d);
    }
}
pub fn smooth_fcurve(fcurve: &mut FCurve, factor: f32) {
    for seg in find_fcurve_segments(fcurve) { smooth_fcurve_segment(fcurve, seg, factor); }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ButterworthCoefficients { pub b: [f64; 3], pub a: [f64; 3] }
pub fn calculate_butterworth_coefficients(cutoff_hz: f64, sample_rate: f64) -> ButterworthCoefficients {
    let k = (std::f64::consts::PI * cutoff_hz / sample_rate.max(1.0)).tan();
    let norm = 1.0 / (1.0 + std::f64::consts::SQRT_2 * k + k * k);
    ButterworthCoefficients {
        b: [k * k * norm, 2.0 * k * k * norm, k * k * norm],
        a: [1.0, 2.0 * (k * k - 1.0) * norm,
            (1.0 - std::f64::consts::SQRT_2 * k + k * k) * norm],
    }
}
pub fn butterworth_filter_value(c: &ButterworthCoefficients, x: [f64; 3], y: [f64; 2]) -> f64 {
    c.b[0]*x[0] + c.b[1]*x[1] + c.b[2]*x[2] - c.a[1]*y[0] - c.a[2]*y[1]
}
pub fn butterworth_smooth_fcurve_segment(fcurve: &mut FCurve, seg: Segment, cutoff: f64, factor: f32) {
    if seg.len() < 3 { return; }
    let coeff = calculate_butterworth_coefficients(cutoff, 24.0);
    let input: Vec<f64> = fcurve.keys[seg.start..seg.end].iter().map(|k| k.key[1] as f64).collect();
    let run = |data: &[f64]| -> Vec<f64> {
        let mut out = vec![0.0; data.len()];
        for i in 0..data.len() {
            let x = [data[i],
                     if i >= 1 { data[i-1] } else { data[0] },
                     if i >= 2 { data[i-2] } else { data[0] }];
            let y = [if i >= 1 { out[i-1] } else { data[0] },
                     if i >= 2 { out[i-2] } else { data[0] }];
            out[i] = butterworth_filter_value(&coeff, x, y);
        }
        out
    };
    let forward = run(&input);
    let mut reversed = forward.clone(); reversed.reverse();
    let mut backward = run(&reversed); backward.reverse();
    for (i, v) in backward.iter().enumerate() {
        let idx = seg.start + i;
        let d = (*v as f32 - fcurve.keys[idx].key[1]) * factor.clamp(0.0, 1.0);
        fcurve.keys[idx].offset_value(d);
    }
}

pub fn decimate_fcurve_segment(fcurve: &mut FCurve, seg: Segment, threshold: f32) -> usize {
    if seg.len() < 3 { return 0; }
    let mut remove: BTreeSet<usize> = BTreeSet::new();
    let mut anchor = seg.start;
    for i in seg.start + 1..seg.end - 1 {
        let (a, b, c) = (fcurve.keys[anchor].key, fcurve.keys[i].key, fcurve.keys[i+1].key);
        let span = c[0] - a[0];
        let expected = if span.abs() < f32::EPSILON { a[1] }
            else { a[1] + (c[1] - a[1]) * (b[0] - a[0]) / span };
        if (b[1] - expected).abs() <= threshold { remove.insert(i); } else { anchor = i; }
    }
    let n = remove.len();
    let mut idx = 0;
    fcurve.keys.retain(|_| { let keep = !remove.contains(&idx); idx += 1; keep });
    n
}
pub fn decimate_fcurve(fcurve: &mut FCurve, threshold: f32) -> usize {
    let mut total = 0;
    for seg in find_fcurve_segments(fcurve).into_iter().rev() {
        total += decimate_fcurve_segment(fcurve, seg, threshold);
    }
    total
}

pub type SlotHandle = i32;
pub const SLOTLESS_SLOT_IDENTIFIER: &str = "";
pub const DEFAULT_LAST_USED_SLOT_HANDLE: SlotHandle = 0x1acca;

#[derive(Clone, Debug, PartialEq)]
pub struct KeyframeCopyBuffer {
    pub slots: BTreeMap<SlotHandle, Vec<FCurve>>,
    pub slot_identifiers: BTreeMap<SlotHandle, String>,
    pub bone_paths: BTreeSet<String>,
    pub first_frame: f32,
    pub last_frame: f32,
    pub current_frame: f32,
    pub last_used_slot_handle: SlotHandle,
}
impl Default for KeyframeCopyBuffer {
    fn default() -> Self {
        Self { slots: BTreeMap::new(), slot_identifiers: BTreeMap::new(),
               bone_paths: BTreeSet::new(), first_frame: f32::INFINITY,
               last_frame: f32::NEG_INFINITY, current_frame: 0.0,
               last_used_slot_handle: DEFAULT_LAST_USED_SLOT_HANDLE }
    }
}
impl KeyframeCopyBuffer {
    pub fn new() -> Self { Self::default() }
    pub fn is_empty(&self) -> bool { self.slots.values().all(|v| v.is_empty()) }
    pub fn num_slots(&self) -> usize { self.slots.len() }
    pub fn is_single_fcurve(&self) -> bool {
        self.slots.values().map(|v| v.len()).sum::<usize>() == 1
    }
    pub fn is_bone(&self, fcurve: &FCurve) -> bool { self.bone_paths.contains(&fcurve.rna_path) }
    pub fn channelbag_for_slot(&mut self, identifier: &str) -> SlotHandle {
        if let Some((h, _)) = self.slot_identifiers.iter().find(|(_, id)| id.as_str() == identifier) {
            return *h;
        }
        self.last_used_slot_handle += 1;
        let handle = self.last_used_slot_handle;
        self.slot_identifiers.insert(handle, identifier.to_string());
        self.slots.entry(handle).or_default();
        handle
    }
    pub fn debug_print(&self) -> String {
        let mut out = format!("KeyframeCopyBuffer: {} slot(s), frames {}..{}\n",
                              self.num_slots(), self.first_frame, self.last_frame);
        for (handle, curves) in &self.slots {
            out.push_str(&format!("  slot {handle} ({:?}): {} fcurve(s)\n",
                                  self.slot_identifiers.get(handle), curves.len()));
            for c in curves {
                out.push_str(&format!("    {}[{}] {} keys\n", c.rna_path, c.array_index, c.keys.len()));
            }
        }
        out
    }
}

pub fn is_animating_bone(rna_path: &str) -> bool { rna_path.starts_with("pose.bones[\"") }

pub fn copy_animedit_keys(curves: &[FCurve], slot_identifier: &str, current_frame: f32)
    -> KeyframeCopyBuffer {
    let mut buffer = KeyframeCopyBuffer::new();
    buffer.current_frame = current_frame;
    let handle = buffer.channelbag_for_slot(slot_identifier);
    for curve in curves {
        let selected: Vec<BezTriple> = curve.keys.iter().filter(|k| k.selected()).copied().collect();
        if selected.is_empty() { continue; }
        for k in &selected {
            buffer.first_frame = buffer.first_frame.min(k.key[0]);
            buffer.last_frame = buffer.last_frame.max(k.key[0]);
        }
        if is_animating_bone(&curve.rna_path) {
            buffer.bone_paths.insert(curve.rna_path.clone());
        }
        let mut copy = curve.clone();
        copy.keys = selected;
        buffer.slots.entry(handle).or_default().push(copy);
    }
    buffer
}

pub fn flip_names(rna_path: &str) -> Option<String> {
    if !is_animating_bone(rna_path) { return None; }
    let pairs = [(".L\"", ".R\""), (".R\"", ".L\""), ("_L\"", "_R\""), ("_R\"", "_L\""),
                 ("-L\"", "-R\""), ("-R\"", "-L\""), ("Left\"", "Right\""),
                 ("Right\"", "Left\""), (".l\"", ".r\""), (".r\"", ".l\"")];
    for (from, to) in pairs {
        if let Some(pos) = rna_path.find(from) {
            let mut out = rna_path.to_string();
            out.replace_range(pos..pos + from.len(), to);
            return Some(out);
        }
    }
    Some(rna_path.to_string())
}

fn property_name(rna_path: &str) -> &str {
    let tail = rna_path.rsplit('.').next().unwrap_or(rna_path);
    tail.split('[').next().unwrap_or(tail)
}
fn component_count(rna_path: &str) -> usize { rna_path.matches('.').count() + 1 }
fn effective_path(path: &str, flip: bool) -> String {
    if flip { flip_names(path).unwrap_or_else(|| path.to_string()) } else { path.to_string() }
}
pub fn pastebuf_match_path_full(target: &FCurve, source: &FCurve, flip: bool) -> bool {
    target.array_index == source.array_index
        && target.rna_path == effective_path(&source.rna_path, flip)
}
pub fn pastebuf_match_path_property_and_component_length(target: &FCurve, source: &FCurve, flip: bool) -> bool {
    let src = effective_path(&source.rna_path, flip);
    target.array_index == source.array_index
        && property_name(&target.rna_path) == property_name(&src)
        && component_count(&target.rna_path) == component_count(&src)
}
pub fn pastebuf_match_path_property(target: &FCurve, source: &FCurve, flip: bool) -> bool {
    let src = effective_path(&source.rna_path, flip);
    target.array_index == source.array_index
        && property_name(&target.rna_path) == property_name(&src)
}
pub fn pastebuf_match_index_only(target: &FCurve, source: &FCurve) -> bool {
    target.array_index == source.array_index
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotMatchMethod { FullPath, PropertyAndComponentLength, Property, IndexOnly }
impl SlotMatchMethod {
    pub fn matches(self, target: &FCurve, source: &FCurve, flip: bool) -> bool {
        match self {
            Self::FullPath => pastebuf_match_path_full(target, source, flip),
            Self::PropertyAndComponentLength =>
                pastebuf_match_path_property_and_component_length(target, source, flip),
            Self::Property => pastebuf_match_path_property(target, source, flip),
            Self::IndexOnly => pastebuf_match_index_only(target, source),
        }
    }
}

pub fn do_curve_mirror_flipping(fcurve: &mut FCurve) {
    let negate = match property_name(&fcurve.rna_path) {
        "location" => fcurve.array_index == 0,
        "rotation_euler" => fcurve.array_index == 1 || fcurve.array_index == 2,
        "rotation_quaternion" => fcurve.array_index == 2 || fcurve.array_index == 3,
        _ => false,
    };
    if negate {
        for k in &mut fcurve.keys {
            k.handle_left[1] = -k.handle_left[1];
            k.key[1] = -k.key[1];
            k.handle_right[1] = -k.handle_right[1];
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PasteOffset { None, Relative, Original }
pub fn paste_get_y_offset(target: &FCurve, source: &FCurve, frame: f32) -> f32 {
    target.evaluate(frame) - source.evaluate(frame)
}

pub fn paste_animedit_keys(buffer: &KeyframeCopyBuffer, targets: &mut [FCurve],
                           method: SlotMatchMethod, flip: bool,
                           offset: PasteOffset, current_frame: f32)
    -> (usize, Vec<AnimAction>) {
    let frame_shift = match offset {
        PasteOffset::None | PasteOffset::Original => 0.0,
        PasteOffset::Relative => current_frame - buffer.current_frame,
    };
    let mut pasted = 0;
    let mut actions = Vec::new();
    for curves in buffer.slots.values() {
        for source in curves {
            for target in targets.iter_mut() {
                if target.is_protected() || !method.matches(target, source, flip) { continue; }
                let mut incoming = source.clone();
                if flip { do_curve_mirror_flipping(&mut incoming); }
                for mut key in incoming.keys {
                    key.offset_frame(frame_shift);
                    key.set_selected(true);
                    target.keys.retain(|k| (k.key[0] - key.key[0]).abs() > 0.001);
                    target.keys.push(key);
                    pasted += 1;
                }
                target.sort_keys();
                actions.push(AnimAction::TagDepsgraph { rna_path: target.rna_path.clone() });
                break;
            }
        }
    }
    if pasted > 0 { actions.push(AnimAction::NotifyKeyframesChanged); }
    (pasted, actions)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn curve(values: &[(f32, f32, bool)]) -> FCurve {
        let mut c = FCurve::new("location", 0);
        c.keys = values.iter().map(|&(f, v, sel)| {
            let mut k = BezTriple::new(f, v);
            k.set_selected(sel);
            k.interpolation = Interpolation::Linear;
            k
        }).collect();
        c
    }
    #[test]
    fn segments_and_blend() {
        let mut c = curve(&[(0.0, 0.0, false), (10.0, 10.0, true), (20.0, 0.0, false)]);
        let segs = find_fcurve_segments(&c);
        assert_eq!(segs, vec![Segment { start: 1, end: 2 }]);
        blend_to_neighbor_fcurve_segment(&mut c, segs[0], 1.0);
        assert!(c.keys[1].key[1].abs() < 1e-5);
    }
    #[test]
    fn clean_and_decimate() {
        let mut c = curve(&[(0.0,0.0,true),(1.0,1.0,true),(2.0,2.0,true),(3.0,9.0,true)]);
        assert_eq!(clean_fcurve(&mut c, 0.01, false), 1);
        let mut d = curve(&[(0.0,0.0,true),(1.0,1.0,true),(2.0,2.0,true),(3.0,3.0,true)]);
        assert_eq!(decimate_fcurve(&mut d, 0.01), 2);
    }
    #[test]
    fn duplicate_and_evaluate() {
        let mut c = curve(&[(0.0, 0.0, true), (10.0, 10.0, false)]);
        assert_eq!(c.evaluate(5.0), 5.0);
        assert_eq!(duplicate_fcurve_keys(&mut c, 20.0), 1);
        assert_eq!(c.keys.len(), 3);
        assert!(c.keys[2].selected());
    }
    #[test]
    fn gauss_and_butterworth() {
        let k = gauss_kernel(2, 1.0);
        assert!((k.iter().sum::<f32>() - 1.0).abs() < 1e-6);
        assert!(k[2] > k[0]);
        let coeff = calculate_butterworth_coefficients(2.0, 24.0);
        assert!(coeff.b[0] > 0.0 && coeff.b[0] < 1.0);
    }
    #[test]
    fn flip_and_match() {
        assert_eq!(flip_names("pose.bones[\"Arm.L\"].location").as_deref(),
                   Some("pose.bones[\"Arm.R\"].location"));
        assert_eq!(flip_names("location"), None);
        let a = FCurve::new("pose.bones[\"Arm.L\"].location", 0);
        let b = FCurve::new("pose.bones[\"Arm.R\"].location", 0);
        assert!(pastebuf_match_path_full(&b, &a, true));
        assert!(!pastebuf_match_path_full(&b, &a, false));
    }
    #[test]
    fn copy_paste_roundtrip() {
        let src = vec![curve(&[(0.0, 1.0, true), (10.0, 2.0, true)])];
        let buffer = copy_animedit_keys(&src, "", 0.0);
        assert!(!buffer.is_empty() && buffer.is_single_fcurve());
        let mut targets = vec![curve(&[(0.0, 0.0, false)])];
        let (n, actions) = paste_animedit_keys(&buffer, &mut targets,
            SlotMatchMethod::FullPath, false, PasteOffset::Relative, 5.0);
        assert_eq!(n, 2);
        assert_eq!(targets[0].keys.len(), 3);
        assert!(!actions.is_empty());
    }
}
