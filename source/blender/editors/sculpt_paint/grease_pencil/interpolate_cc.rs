//! Grease-pencil editor logic mirroring upstream `source/blender/editors/sculpt_paint/grease_pencil/interpolate.cc`.
//! Operator/brush logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/grease_pencil/interpolate.cc";
pub const ORIGINAL_LINES: u32 = 1512;
pub const STATUS: &str = "written-partial: modal operator, drawing/layer access and curve resampling internals are stand-ins; pairing, flip, easing and factor logic implemented";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 { pub x: f32, pub y: f32 }
impl Vec2 {
    pub fn new(x: f32, y: f32) -> Self { Self { x, y } }
    pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y)}
    pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y)}
    pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s)}
    pub fn length(self)->f32{(self.x*self.x+self.y*self.y).sqrt()}
    pub fn distance(self,o:Self)->f32{self.sub(o).length()}
    pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y}
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: f32, pub y: f32, pub z: f32 }
impl Vec3 {
    pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}
    pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}
    pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}
    pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)}
    pub fn length(self)->f32{(self.x*self.x+self.y*self.y+self.z*self.z).sqrt()}
}
pub const GRAIN_SIZE: usize = 4096;
/// Screen delta -> layer-space delta stand-in (identity in XY).
pub fn project_delta(delta: Vec2) -> Vec3 { Vec3::new(delta.x, delta.y, 0.0) }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Color4 { pub r: f32, pub g: f32, pub b: f32, pub a: f32 }
impl Color4 {
    pub fn new(r:f32,g:f32,b:f32,a:f32)->Self{Self{r,g,b,a}}
    pub fn interpolate(self, o: Self, f: f32) -> Self {
        Self::new(self.r+(o.r-self.r)*f, self.g+(o.g-self.g)*f,
                  self.b+(o.b-self.b)*f, self.a+(o.a-self.a)*f)
    }
    pub fn premultiply(self) -> Self {
        Self::new(self.r*self.a, self.g*self.a, self.b*self.a, self.a)
    }
    pub fn unpremultiply(self) -> Self {
        if self.a > 0.0 { Self::new(self.r/self.a, self.g/self.a, self.b/self.a, self.a) }
        else { self }
    }
}
pub const FILL_GRAIN_SIZE: usize = 1024;

pub const OPERATOR_IDNAME: &str = "GREASE_PENCIL_OT_interpolate";
pub const SEQUENCE_OPERATOR_IDNAME: &str = "GREASE_PENCIL_OT_interpolate_sequence";
pub const FACTOR_MIN: f32 = -1.0;
pub const FACTOR_MAX: f32 = 2.0;
pub const SHIFT_RANGE: (f32, f32) = (-1.0, 1.0);
pub const SHIFT_SOFT_RANGE: (f32, f32) = (-0.9, 0.9);
pub const SMOOTH_STEPS_DEFAULT: i32 = 1;
pub const SMOOTH_STEPS_RANGE: (i32, i32) = (1, 3);
pub const SMOOTH_FACTOR_RANGE: (f32, f32) = (0.0, 2.0);
pub const BACK_DEFAULT: f32 = 1.702;
pub const AMPLITUDE_DEFAULT: f32 = 0.15;
pub const PERIOD_DEFAULT: f32 = 0.15;
pub const WHEEL_STEP: f32 = 0.01;
pub const AUTO_FLIP_MIN_ANGLE_RAD: f32 = 0.2617993877991494; // 15 degrees
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterpolationType { Linear, CurveMap, Back, Bounce, Circular,
                             Cubic, Elastic, Exponential, Quadratic,
                             Quartic, Quintic, Sine }
pub const INTERPOLATION_TYPE_ITEMS: &[(InterpolationType, &str, &str)] = &[
    (InterpolationType::Linear, "LINEAR", "Linear"),
    (InterpolationType::CurveMap, "CUSTOM", "Custom"),
    (InterpolationType::Sine, "SINE", "Sinusoidal"),
    (InterpolationType::Quadratic, "QUAD", "Quadratic"),
    (InterpolationType::Cubic, "CUBIC", "Cubic"),
    (InterpolationType::Quartic, "QUART", "Quartic"),
    (InterpolationType::Quintic, "QUINT", "Quintic"),
    (InterpolationType::Exponential, "EXPO", "Exponential"),
    (InterpolationType::Circular, "CIRC", "Circular"),
    (InterpolationType::Back, "BACK", "Back"),
    (InterpolationType::Bounce, "BOUNCE", "Bounce"),
    (InterpolationType::Elastic, "ELASTIC", "Elastic"),
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlipMode { None, Flip, FlipAuto }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayerMode { Active, All }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Easing { EaseIn, EaseOut, EaseInOut, Linear }
fn bounce_out(mut t: f32) -> f32 {
    if t < 1.0 / 2.75 { 7.5625 * t * t }
    else if t < 2.0 / 2.75 { t -= 1.5 / 2.75; 7.5625 * t * t + 0.75 }
    else if t < 2.5 / 2.75 { t -= 2.25 / 2.75; 7.5625 * t * t + 0.9375 }
    else { t -= 2.625 / 2.75; 7.5625 * t * t + 0.984375 }
}
fn elastic_out(t: f32, amplitude: f32, period: f32) -> f32 {
    if t <= 0.0 { return 0.0; }
    if t >= 1.0 { return 1.0; }
    let p = if period <= 0.0 { 0.3 } else { period };
    let a = amplitude.max(1.0);
    let s = p / (2.0 * std::f32::consts::PI) * (1.0 / a).asin();
    a * 2f32.powf(-10.0 * t)
        * ((t - s) * 2.0 * std::f32::consts::PI / p).sin() + 1.0
}
/// Easing equations with begin=0, change=1, duration=1 (upstream call).
/// `custom` evaluates the curve map for InterpolationType::CurveMap.
pub fn easing_calc(easing: Easing, kind: InterpolationType, back: f32,
                   amplitude: f32, period: f32,
                   custom: &dyn Fn(f32) -> f32, time: f32) -> f32 {
    let t = time;
    let power = |n: i32| match easing {
        Easing::EaseIn => t.powi(n),
        Easing::EaseOut => 1.0 - (1.0 - t).powi(n),
        _ => if t < 0.5 { 2f32.powi(n - 1) * t.powi(n) }
             else { 1.0 - (-2.0 * t + 2.0).powi(n) / 2.0 },
    };
    match kind {
        InterpolationType::Linear => t,
        InterpolationType::CurveMap => custom(t),
        InterpolationType::Quadratic => power(2),
        InterpolationType::Cubic => power(3),
        InterpolationType::Quartic => power(4),
        InterpolationType::Quintic => power(5),
        InterpolationType::Sine => match easing {
            Easing::EaseIn => 1.0 - (t * std::f32::consts::FRAC_PI_2).cos(),
            Easing::EaseOut => (t * std::f32::consts::FRAC_PI_2).sin(),
            _ => -(std::f32::consts::PI * t).cos() / 2.0 + 0.5,
        },
        InterpolationType::Exponential => match easing {
            Easing::EaseIn => if t <= 0.0 { 0.0 } else { 2f32.powf(10.0 * t - 10.0) },
            Easing::EaseOut => if t >= 1.0 { 1.0 } else { 1.0 - 2f32.powf(-10.0 * t) },
            _ => if t <= 0.0 { 0.0 } else if t >= 1.0 { 1.0 }
                 else if t < 0.5 { 2f32.powf(20.0 * t - 10.0) / 2.0 }
                 else { (2.0 - 2f32.powf(-20.0 * t + 10.0)) / 2.0 },
        },
        InterpolationType::Circular => match easing {
            Easing::EaseIn => 1.0 - (1.0 - t * t).max(0.0).sqrt(),
            Easing::EaseOut => (1.0 - (t - 1.0) * (t - 1.0)).max(0.0).sqrt(),
            _ => if t < 0.5 { (1.0 - (1.0 - 4.0 * t * t).max(0.0).sqrt()) / 2.0 }
                 else { ((1.0 - (-2.0 * t + 2.0).powi(2)).max(0.0).sqrt() + 1.0) / 2.0 },
        },
        InterpolationType::Back => {
            let c = back;
            match easing {
                Easing::EaseIn => (c + 1.0) * t * t * t - c * t * t,
                Easing::EaseInOut => {
                    let c2 = c * 1.525;
                    if t < 0.5 { (2.0 * t).powi(2) * ((c2 + 1.0) * 2.0 * t - c2) / 2.0 }
                    else { ((2.0 * t - 2.0).powi(2)
                            * ((c2 + 1.0) * (t * 2.0 - 2.0) + c2) + 2.0) / 2.0 }
                }
                _ => 1.0 + (c + 1.0) * (t - 1.0).powi(3) + c * (t - 1.0).powi(2),
            }
        }
        InterpolationType::Bounce => match easing {
            Easing::EaseIn => 1.0 - bounce_out(1.0 - t),
            Easing::EaseInOut => if t < 0.5 { (1.0 - bounce_out(1.0 - 2.0 * t)) / 2.0 }
                                 else { (1.0 + bounce_out(2.0 * t - 1.0)) / 2.0 },
            _ => bounce_out(t),
        },
        InterpolationType::Elastic => match easing {
            Easing::EaseIn => 1.0 - elastic_out(1.0 - t, amplitude, period),
            Easing::EaseInOut => if t < 0.5 {
                    (1.0 - elastic_out(1.0 - 2.0 * t, amplitude, period)) / 2.0 }
                else { (1.0 + elastic_out(2.0 * t - 1.0, amplitude, period)) / 2.0 },
            _ => elastic_out(t, amplitude, period),
        },
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InterpolationPairs {
    pub from_frames: Vec<i32>, pub to_frames: Vec<i32>,
    pub from_curves: Vec<i32>, pub to_curves: Vec<i32>,
}
impl InterpolationPairs {
    pub fn len(&self) -> usize { self.from_curves.len() }
    pub fn is_empty(&self) -> bool { self.from_curves.is_empty() }
}
/// Keyframe interval around `frame`: (prev key <= frame, next key > frame),
/// optionally skipping breakdown keyframes.
pub fn find_frames_interval(keys: &[(i32, bool)], frame: i32,
                            exclude_breakdowns: bool) -> Option<(i32, i32)> {
    let usable: Vec<i32> = keys.iter()
        .filter(|(_, is_breakdown)| !(exclude_breakdowns && *is_breakdown))
        .map(|(f, _)| *f).collect();
    let from = usable.iter().filter(|&&f| f <= frame).max().copied()?;
    let to = usable.iter().filter(|&&f| f > frame).min().copied()?;
    Some((from, to))
}
pub fn init_factor(current_frame: i32, interval: Option<(i32, i32)>) -> f32 {
    match interval {
        Some((first, second)) =>
            (current_frame - first) as f32 / (second - first + 1) as f32,
        None => 0.5,
    }
}
/// Pair curves by index between two drawings (selection-aware stand-in).
pub fn find_curve_mapping(from_frame: i32, to_frame: i32,
    from_curves: &[i32], to_curves: &[i32]) -> InterpolationPairs {
    let n = from_curves.len().min(to_curves.len());
    InterpolationPairs {
        from_frames: vec![from_frame; n], to_frames: vec![to_frame; n],
        from_curves: from_curves[..n].to_vec(), to_curves: to_curves[..n].to_vec(),
    }
}
/// Offsets of runs of equal (from,to) frame pairs in sorted order.
pub fn find_curve_pair_offsets(pairs: &InterpolationPairs, order: &[usize]) -> Vec<usize> {
    let mut offsets = Vec::new();
    let (mut prev_from, mut prev_to, mut count) = (i32::MIN, i32::MIN, 0usize);
    for &i in order {
        if pairs.from_frames[i] != prev_from || pairs.to_frames[i] != prev_to {
            if count > 0 { offsets.push(count); }
            count = 0;
            prev_from = pairs.from_frames[i];
            prev_to = pairs.to_frames[i];
        }
        count += 1;
    }
    if count > 0 { offsets.push(count); }
    if offsets.is_empty() { return offsets; }
    let mut accumulated = vec![0usize];
    for c in offsets { accumulated.push(accumulated.last().unwrap() + c); }
    accumulated
}
fn segments_cross(a: Vec3, b: Vec3, c: Vec3, d: Vec3) -> bool {
    let orient = |p: Vec3, q: Vec3, r: Vec3| {
        (q.x - p.x) * (r.y - p.y) - (q.y - p.y) * (r.x - p.x)
    };
    let (o1, o2, o3, o4) = (orient(a,b,c), orient(a,b,d), orient(c,d,a), orient(c,d,b));
    o1.signum() != o2.signum() && o3.signum() != o4.signum()
        && o1 != 0.0 && o2 != 0.0 && o3 != 0.0 && o4 != 0.0
}
pub fn compute_auto_flip(from: &[Vec3], to: &[Vec3]) -> bool {
    if from.len() < 2 || to.len() < 2 { return false; }
    let (ff, fl) = (from[0], from[from.len() - 1]);
    let (tf, tl) = (to[0], to[to.len() - 1]);
    if segments_cross(ff, tf, fl, tl) {
        let v1 = tf.sub(ff); let v2 = tl.sub(fl);
        let (l1, l2) = (v1.length(), v2.length());
        if l1 > 0.0 && l2 > 0.0 {
            let cos = (v1.x*v2.x + v1.y*v2.y + v1.z*v2.z) / (l1 * l2);
            if cos.clamp(-1.0, 1.0).acos() < AUTO_FLIP_MIN_ANGLE_RAD {
                let d = |a: Vec3, b: Vec3| a.sub(b).length().powi(2);
                if d(ff, tf) >= d(fl, tf) { return d(fl, tf) >= d(fl, tl); }
                return d(ff, tf) < d(ff, tl);
            }
        }
        return true;
    }
    let a = fl.sub(ff); let b = tl.sub(tf);
    a.x * b.x + a.y * b.y + a.z * b.z < 0.0
}
/// Resample a polyline to `count` points by arc length.
pub fn resample(points: &[Vec3], count: usize) -> Vec<Vec3> {
    if points.is_empty() || count == 0 { return Vec::new(); }
    if points.len() == 1 || count == 1 { return vec![points[0]; count]; }
    let mut lengths = vec![0.0f32];
    for w in points.windows(2) {
        lengths.push(lengths.last().unwrap() + w[0].sub(w[1]).length());
    }
    let total = *lengths.last().unwrap();
    (0..count).map(|i| {
        let target = total * i as f32 / (count - 1) as f32;
        let seg = lengths.windows(2).position(|w| target <= w[1])
            .unwrap_or(lengths.len() - 2);
        let (l0, l1) = (lengths[seg], lengths[seg + 1]);
        let f = if l1 > l0 { (target - l0) / (l1 - l0) } else { 0.0 };
        points[seg].add(points[seg + 1].sub(points[seg]).scale(f))
    }).collect()
}
/// Interpolate one curve pair; point count = max of the two (resampled).
pub fn interpolate_curve(from: &[Vec3], to: &[Vec3], mix_factor: f32,
                         flip: FlipMode) -> Vec<Vec3> {
    let count = from.len().max(to.len());
    if count == 0 { return Vec::new(); }
    let from_r = resample(from, count);
    let mut to_r = resample(to, count);
    let do_flip = match flip {
        FlipMode::Flip => true,
        FlipMode::None => false,
        FlipMode::FlipAuto => compute_auto_flip(from, to),
    };
    if do_flip { to_r.reverse(); }
    from_r.iter().zip(&to_r)
        .map(|(a, b)| a.add(b.sub(*a).scale(mix_factor))).collect()
}
#[derive(Clone, Debug)]
pub struct InterpolateOpData {
    pub exclude_breakdowns: bool, pub shift: f32, pub init_factor: f32,
    pub flip_mode: FlipMode, pub smooth_factor: f32, pub smooth_steps: i32,
    pub active_layer_index: i32,
}
impl InterpolateOpData {
    pub fn mix_factor(&self) -> f32 { self.init_factor + self.shift }
    pub fn adjust_wheel(&mut self, direction: i32) {
        let delta = if direction > 0 { WHEEL_STEP } else { -WHEEL_STEP };
        self.shift = (self.mix_factor() + delta).clamp(FACTOR_MIN, FACTOR_MAX)
            - self.init_factor;
    }
    pub fn adjust_mouse(&mut self, mouse_x: f32, region_width: f32) {
        if region_width <= 0.0 { return; }
        let factor = (mouse_x / region_width).clamp(FACTOR_MIN, FACTOR_MAX);
        self.shift = factor - self.init_factor;
    }
    pub fn status_percent(&self) -> i32 { (self.mix_factor() * 100.0) as i32 }
}
/// Sequence: frames generated every `step` between extremes.
pub fn sequence_frames(from: i32, to: i32, step: i32) -> Vec<i32> {
    let step = step.max(1);
    let mut frames = Vec::new();
    let mut f = from + step;
    while f < to { frames.push(f); f += step; }
    frames
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn easing_and_factor() {
        assert_eq!(easing_calc(Easing::EaseIn, InterpolationType::Linear,
            BACK_DEFAULT, AMPLITUDE_DEFAULT, PERIOD_DEFAULT, &|t| t, 0.3), 0.3);
        assert!((easing_calc(Easing::EaseOut, InterpolationType::Bounce,
            BACK_DEFAULT, AMPLITUDE_DEFAULT, PERIOD_DEFAULT, &|t| t, 1.0) - 1.0).abs() < 1e-5);
        assert_eq!(init_factor(5, Some((0, 9))), 0.5);
        let keys = [(0,false),(5,true),(10,false)];
        assert_eq!(find_frames_interval(&keys, 5, true), Some((0,10)));
        let mid = interpolate_curve(&[Vec3::new(0.0,0.0,0.0), Vec3::new(2.0,0.0,0.0)],
            &[Vec3::new(0.0,2.0,0.0), Vec3::new(2.0,2.0,0.0)], 0.5, FlipMode::None);
        assert_eq!(mid[0].y, 1.0);
        assert_eq!(sequence_frames(0, 10, 3), vec![3,6,9]);
    } }
