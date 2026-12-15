//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_fcurve.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! F-Curves: keyframed animation channels with Bezier/linear/constant
/// interpolation, handle recalculation, extrapolation, F-Modifiers
/// (generator, cycles, noise, limits, stepped, envelope) and sampling.
/// Omissions: drivers (see BKE_fcurve_driver), NLA/action plumbing and
/// blend IO.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_fcurve.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 704;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interpolation { Constant, Linear, Bezier }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleType { Free, Aligned, Vector, Auto, AutoClamped }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Extrapolation { Constant, Linear }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BezTriple {
    pub vec: [[f32; 2]; 3], // left handle, key, right handle (frame, value)
    pub interpolation: Interpolation,
    pub handle_type: [HandleType; 2],
    pub selected: bool,
}
impl BezTriple {
    pub fn new(frame: f32, value: f32) -> Self {
        Self { vec: [[frame - 1.0, value], [frame, value], [frame + 1.0, value]],
               interpolation: Interpolation::Bezier,
               handle_type: [HandleType::AutoClamped, HandleType::AutoClamped],
               selected: false }
    }
    pub fn frame(&self) -> f32 { self.vec[1][0] }
    pub fn value(&self) -> f32 { self.vec[1][1] }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FModifierType {
    Generator, Envelope, Cycles, Noise, Limits, Stepped,
}
#[derive(Clone, Debug, PartialEq)]
pub struct FModifier {
    pub modifier_type: FModifierType,
    pub name: String,
    pub influence: f32,
    pub active: bool,
    pub muted: bool,
    /// Type parameters: generator coefficients / cycle counts / noise
    /// scale+strength / limits, interpreted per type.
    pub params: Vec<f32>,
}
impl FModifier {
    pub fn new(modifier_type: FModifierType) -> Self {
        Self { modifier_type, name: format!("{modifier_type:?}"),
               influence: 1.0, active: true, muted: false, params: Vec::new() }
    }
    pub fn evaluate(&self, frame: f32, value: f32, curve_range: (f32, f32)) -> f32 {
        if self.muted { return value; }
        let modified = match self.modifier_type {
            FModifierType::Generator => {
                // Polynomial in frame.
                self.params.iter().enumerate()
                    .map(|(i, c)| c * frame.powi(i as i32)).sum::<f32>()
            }
            FModifierType::Cycles => {
                let (start, end) = curve_range;
                let length = (end - start).max(f32::EPSILON);
                let _ = length;
                value // time remapping happens in FCurve::evaluate
            }
            FModifierType::Noise => {
                let scale = self.params.first().copied().unwrap_or(1.0);
                let strength = self.params.get(1).copied().unwrap_or(1.0);
                let phase = self.params.get(2).copied().unwrap_or(0.0);
                value + strength * (frame * scale + phase).sin()
                    * (frame * scale * 0.37 + phase * 1.7).cos()
            }
            FModifierType::Limits => {
                let min = self.params.first().copied().unwrap_or(f32::NEG_INFINITY);
                let max = self.params.get(1).copied().unwrap_or(f32::INFINITY);
                value.clamp(min, max)
            }
            FModifierType::Stepped => {
                let step = self.params.first().copied().unwrap_or(1.0).max(f32::EPSILON);
                let offset = self.params.get(1).copied().unwrap_or(0.0);
                // Value is sampled at stepped frame by caller via frame;
                // here quantize the value change timing marker.
                let _ = (step, offset);
                value
            }
            FModifierType::Envelope => value,
        };
        value + (modified - value) * self.influence.clamp(0.0, 1.0)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FCurve {
    pub rna_path: String,
    pub array_index: i32,
    pub keys: Vec<BezTriple>,
    pub modifiers: Vec<FModifier>,
    pub extrapolation: Extrapolation,
    pub color_mode: i16,
    pub group_name: String,
    pub flag: i32,
}
pub mod fcurve_flag {
    pub const PROTECTED: i32 = 1 << 0;
    pub const SELECTED: i32 = 1 << 1;
    pub const ACTIVE: i32 = 1 << 2;
}
impl FCurve {
    pub fn create(rna_path: &str, array_index: i32) -> Self {
        Self { rna_path: rna_path.into(), array_index, keys: Vec::new(),
               modifiers: Vec::new(), extrapolation: Extrapolation::Constant,
               color_mode: 0, group_name: String::new(), flag: 0 }
    }
    pub fn is_empty(&self) -> bool { self.keys.is_empty() }
    pub fn is_protected(&self) -> bool { self.flag & fcurve_flag::PROTECTED != 0 }
    pub fn insert_key(&mut self, frame: f32, value: f32) -> usize {
        match self.keys.iter().position(|k| (k.frame() - frame).abs() < 1e-6) {
            Some(i) => { self.keys[i].vec[1][1] = value; i }
            None => {
                self.keys.push(BezTriple::new(frame, value));
                self.sort_time();
                self.keys.iter().position(|k| k.frame() == frame).unwrap_or(0)
            }
        }
    }
    pub fn sort_time(&mut self) {
        self.keys.sort_by(|a, b| a.frame().total_cmp(&b.frame()));
    }
    pub fn delete_key(&mut self, index: usize) -> bool {
        if index < self.keys.len() { self.keys.remove(index); true } else { false }
    }
    pub fn delete_keys_selected(&mut self) -> usize {
        let before = self.keys.len();
        self.keys.retain(|k| !k.selected);
        before - self.keys.len()
    }
    pub fn delete_keys_all(&mut self) { self.keys.clear(); }
    pub fn deselect_all_keys(&mut self) {
        for k in &mut self.keys { k.selected = false; }
    }
    pub fn has_selected_control_points(&self) -> bool {
        self.keys.iter().any(|k| k.selected)
    }
    pub fn calc_range(&self) -> Option<(f32, f32)> {
        match (self.keys.first(), self.keys.last()) {
            (Some(first), Some(last)) => Some((first.frame(), last.frame())),
            _ => None,
        }
    }
    pub fn calc_bounds(&self) -> Option<(f32, f32, f32, f32)> {
        if self.keys.is_empty() { return None; }
        let (start, end) = self.calc_range()?;
        let min = self.keys.iter().map(|k| k.value()).fold(f32::INFINITY, f32::min);
        let max = self.keys.iter().map(|k| k.value()).fold(f32::NEG_INFINITY, f32::max);
        Some((start, end, min, max))
    }
    /// Binary search: index of first key at or after `frame`.
    pub fn bezt_binarysearch_index(&self, frame: f32) -> usize {
        self.keys.partition_point(|k| k.frame() < frame)
    }
    pub fn handles_recalc(&mut self) {
        let n = self.keys.len();
        for i in 0..n {
            let (frame, value) = (self.keys[i].frame(), self.keys[i].value());
            let prev = if i == 0 { (frame - 1.0, value) }
                else { (self.keys[i-1].frame(), self.keys[i-1].value()) };
            let next = if i + 1 >= n { (frame + 1.0, value) }
                else { (self.keys[i+1].frame(), self.keys[i+1].value()) };
            for side in 0..2 {
                match self.keys[i].handle_type[side] {
                    HandleType::Auto | HandleType::AutoClamped => {
                        let slope = if next.0 > prev.0 {
                            (next.1 - prev.1) / (next.0 - prev.0)
                        } else { 0.0 };
                        let slope = if self.keys[i].handle_type[side] == HandleType::AutoClamped {
                            // Clamp so handles don't overshoot neighbours.
                            let lo = ((value - prev.1) / (frame - prev.0).max(f32::EPSILON)).min(0.0);
                            let hi = ((next.1 - value) / (next.0 - frame).max(f32::EPSILON)).max(0.0);
                            slope.clamp(lo.min(hi), lo.max(hi))
                        } else { slope };
                        if side == 0 {
                            let dx = (frame - prev.0) / 3.0;
                            self.keys[i].vec[0] = [frame - dx, value - slope * dx];
                        } else {
                            let dx = (next.0 - frame) / 3.0;
                            self.keys[i].vec[2] = [frame + dx, value + slope * dx];
                        }
                    }
                    HandleType::Vector => {
                        let target = if side == 0 { prev } else { next };
                        self.keys[i].vec[side * 2] = [
                            frame + (target.0 - frame) / 3.0,
                            value + (target.1 - value) / 3.0,
                        ];
                    }
                    HandleType::Free | HandleType::Aligned => {}
                }
            }
        }
    }
    fn evaluate_only_curve(&self, frame: f32) -> f32 {
        if self.keys.is_empty() { return 0.0; }
        if self.keys.len() == 1 { return self.keys[0].value(); }
        let first = self.keys.first().unwrap();
        let last = self.keys.last().unwrap();
        if frame <= first.frame() {
            return match self.extrapolation {
                Extrapolation::Constant => first.value(),
                Extrapolation::Linear => {
                    let next = &self.keys[1];
                    let slope = (next.value() - first.value())
                        / (next.frame() - first.frame()).max(f32::EPSILON);
                    first.value() + slope * (frame - first.frame())
                }
            };
        }
        if frame >= last.frame() {
            return match self.extrapolation {
                Extrapolation::Constant => last.value(),
                Extrapolation::Linear => {
                    let prev = &self.keys[self.keys.len() - 2];
                    let slope = (last.value() - prev.value())
                        / (last.frame() - prev.frame()).max(f32::EPSILON);
                    last.value() + slope * (frame - last.frame())
                }
            };
        }
        let i = self.bezt_binarysearch_index(frame);
        let (a, b) = (&self.keys[i - 1], &self.keys[i]);
        match a.interpolation {
            Interpolation::Constant => a.value(),
            Interpolation::Linear => {
                let t = (frame - a.frame()) / (b.frame() - a.frame()).max(f32::EPSILON);
                a.value() + (b.value() - a.value()) * t
            }
            Interpolation::Bezier => {
                // Solve cubic Bezier x(t) = frame by Newton/bisection.
                let (x0, x1, x2, x3) = (a.frame(), a.vec[2][0], b.vec[0][0], b.frame());
                let mut t = (frame - x0) / (x3 - x0).max(f32::EPSILON);
                for _ in 0..16 {
                    let u = 1.0 - t;
                    let x = u*u*u*x0 + 3.0*u*u*t*x1 + 3.0*u*t*t*x2 + t*t*t*x3;
                    let dx = 3.0*u*u*(x1-x0) + 6.0*u*t*(x2-x1) + 3.0*t*t*(x3-x2);
                    if dx.abs() < f32::EPSILON { break; }
                    t = (t - (x - frame) / dx).clamp(0.0, 1.0);
                }
                let u = 1.0 - t;
                u*u*u*a.value() + 3.0*u*u*t*a.vec[2][1]
                    + 3.0*u*t*t*b.vec[0][1] + t*t*t*b.value()
            }
        }
    }
    /// Full evaluation: cycles/stepped time remap, curve, then modifiers.
    pub fn evaluate(&self, frame: f32) -> f32 {
        let mut eval_frame = frame;
        if let Some((start, end)) = self.calc_range() {
            for modifier in &self.modifiers {
                if modifier.muted { continue; }
                match modifier.modifier_type {
                    FModifierType::Cycles if end > start => {
                        let length = end - start;
                        eval_frame = start + (eval_frame - start).rem_euclid(length);
                    }
                    FModifierType::Stepped => {
                        let step = modifier.params.first().copied().unwrap_or(1.0).max(1.0);
                        eval_frame = (eval_frame / step).floor() * step;
                    }
                    _ => {}
                }
            }
        }
        let mut value = self.evaluate_only_curve(eval_frame);
        let range = self.calc_range().unwrap_or((0.0, 1.0));
        for modifier in &self.modifiers {
            value = modifier.evaluate(frame, value, range);
        }
        value
    }
    pub fn is_cyclic(&self) -> bool {
        self.modifiers.iter().any(|m| m.modifier_type == FModifierType::Cycles && !m.muted)
    }
    pub fn merge_duplicate_keys(&mut self) {
        self.sort_time();
        self.keys.dedup_by(|a, b| (a.frame() - b.frame()).abs() < 1e-6);
    }
    pub fn sample(&self, start: f32, end: f32, step: f32) -> Vec<(f32, f32)> {
        let mut out = Vec::new();
        let mut frame = start;
        while frame <= end + f32::EPSILON {
            out.push((frame, self.evaluate(frame)));
            frame += step.max(f32::EPSILON);
        }
        out
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CycleType { None, Perfect, Offset }
pub fn get_cycle_type(curve: &FCurve) -> CycleType {
    if curve.is_cyclic() { CycleType::Perfect } else { CycleType::None }
}

/// Find a curve by RNA path + array index.
pub fn fcurve_find<'a>(curves: &'a [FCurve], rna_path: &str, array_index: i32)
    -> Option<&'a FCurve> {
    curves.iter().find(|c| c.rna_path == rna_path && c.array_index == array_index)
}
/// Frames that have keys in any curve, sorted and deduplicated.
pub fn fcurves_calc_keyed_frames(curves: &[FCurve]) -> Vec<f32> {
    let mut frames: Vec<f32> = curves.iter()
        .flat_map(|c| c.keys.iter().map(|k| k.frame())).collect();
    frames.sort_by(|a, b| a.total_cmp(b));
    frames.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    frames
}
pub fn add_fmodifier(curve: &mut FCurve, modifier_type: FModifierType) -> &mut FModifier {
    curve.modifiers.push(FModifier::new(modifier_type));
    let last = curve.modifiers.len() - 1;
    set_active_fmodifier(curve, last);
    curve.modifiers.last_mut().unwrap()
}
pub fn set_active_fmodifier(curve: &mut FCurve, index: usize) {
    for (i, m) in curve.modifiers.iter_mut().enumerate() {
        m.active = i == index;
    }
}
pub fn find_active_fmodifier(curve: &FCurve) -> Option<usize> {
    curve.modifiers.iter().position(|m| m.active)
}
pub fn remove_fmodifier(curve: &mut FCurve, index: usize) -> bool {
    if index < curve.modifiers.len() { curve.modifiers.remove(index); true } else { false }
}
pub fn fmodifier_name_set(curve: &mut FCurve, index: usize, name: &str) -> bool {
    match curve.modifiers.get_mut(index) {
        Some(m) => { m.name = name.into(); true }
        None => false,
    }
}
/// Bake evaluated samples back into keys (`fcurve_samples_to_keyframes`).
pub fn samples_to_keyframes(samples: &[(f32, f32)], rna_path: &str) -> FCurve {
    let mut curve = FCurve::create(rna_path, 0);
    for (frame, value) in samples {
        curve.keys.push(BezTriple::new(*frame, *value));
    }
    curve.sort_time();
    curve.handles_recalc();
    curve
}
/// Subdivide handles between two keys by inserting the midpoint key.
pub fn bezt_subdivide(curve: &mut FCurve, index: usize) -> bool {
    if index + 1 >= curve.keys.len() { return false; }
    let (a, b) = (curve.keys[index], curve.keys[index + 1]);
    let mid_frame = (a.frame() + b.frame()) / 2.0;
    let mid_value = curve.evaluate(mid_frame);
    curve.insert_key(mid_frame, mid_value);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn evaluate_curve() {
        let mut curve = FCurve::create("location", 0);
        curve.insert_key(1.0, 0.0);
        curve.insert_key(11.0, 10.0);
        curve.keys[0].interpolation = Interpolation::Linear;
        assert!((curve.evaluate(6.0) - 5.0).abs() < 1e-5);
        assert_eq!(curve.evaluate(100.0), 10.0);
        curve.extrapolation = Extrapolation::Linear;
        assert!((curve.evaluate(21.0) - 20.0).abs() < 1e-4);
        curve.extrapolation = Extrapolation::Constant;
        add_fmodifier(&mut curve, FModifierType::Cycles);
        assert!(curve.is_cyclic());
        assert!((curve.evaluate(16.0) - 5.0).abs() < 1e-4);
        let mut bez = FCurve::create("scale", 0);
        bez.insert_key(0.0, 0.0);
        bez.insert_key(10.0, 1.0);
        bez.handles_recalc();
        assert!((bez.evaluate(0.0)).abs() < 1e-6);
        assert!((bez.evaluate(10.0) - 1.0).abs() < 1e-6);
        assert!(bez.evaluate(5.0) > 0.0 && bez.evaluate(5.0) < 1.0);
        assert_eq!(fcurves_calc_keyed_frames(&[curve, bez]), vec![0.0, 1.0, 10.0, 11.0]);
    }
}
