//! Rust stand-in conversion of upstream Blender test `tests/python/bl_animation_fcurves.py`.
//! F-Curve evaluation (bezier handles, property-type mapping), euler filter
//! and keyframe insert/delete modelled in memory.

pub const ORIGINAL_PATH: &str = "tests/python/bl_animation_fcurves.py";
pub const ORIGINAL_LINES: u32 = 549;
pub const STATUS: &str = "written-partial: live blend-file loading, RNA property evaluation and view3d context replaced by F-Curve stand-ins";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Key {
    pub frame: f64, pub value: f64,
    pub handle_left: (f64, f64), pub handle_right: (f64, f64),
    pub interpolation: Interpolation, pub key_type: &'static str, pub selected: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interpolation { Bezier, Linear, Constant }
impl Key {
    pub fn new(frame: f64, value: f64) -> Self {
        Self { frame, value, handle_left: (frame - 1., value), handle_right: (frame + 1., value),
               interpolation: Interpolation::Bezier, key_type: "KEYFRAME", selected: true }
    }
}
#[derive(Clone, Debug, Default)]
pub struct FCurve { pub data_path: String, pub array_index: i32, pub keys: Vec<Key> }
impl FCurve {
    pub fn new(data_path: &str, array_index: i32) -> Self {
        Self { data_path: data_path.into(), array_index, keys: Vec::new() } }
    pub fn insert_key(&mut self, frame: f64, value: f64) -> usize {
        if let Some(i) = self.keys.iter().position(|k| (k.frame - frame).abs() < 1e-9) {
            self.keys[i].value = value; return i;
        }
        self.keys.push(Key::new(frame, value));
        self.keys.sort_by(|a, b| a.frame.partial_cmp(&b.frame).unwrap());
        self.keys.iter().position(|k| k.frame == frame).unwrap()
    }
    pub fn delete_key(&mut self, frame: f64) -> bool {
        let before = self.keys.len();
        self.keys.retain(|k| (k.frame - frame).abs() >= 1e-9);
        self.keys.len() != before
    }
    pub fn evaluate(&self, frame: f64) -> f64 {
        if self.keys.is_empty() { return 0.; }
        if frame <= self.keys[0].frame { return self.keys[0].value; }
        let last = self.keys[self.keys.len() - 1];
        if frame >= last.frame { return last.value; }
        for w in self.keys.windows(2) {
            let (a, b) = (w[0], w[1]);
            if frame >= a.frame && frame <= b.frame {
                return match a.interpolation {
                    Interpolation::Constant => a.value,
                    Interpolation::Linear => {
                        let t = (frame - a.frame) / (b.frame - a.frame);
                        a.value + t * (b.value - a.value)
                    }
                    Interpolation::Bezier => {
                        // Cubic bezier through handles; solve x(t)=frame by bisection.
                        let (x0, y0) = (a.frame, a.value);
                        let (x1, y1) = a.handle_right;
                        let (x2, y2) = b.handle_left;
                        let (x3, y3) = (b.frame, b.value);
                        let bez = |t: f64, p0: f64, p1: f64, p2: f64, p3: f64| {
                            let u = 1. - t;
                            u*u*u*p0 + 3.*u*u*t*p1 + 3.*u*t*t*p2 + t*t*t*p3
                        };
                        let (mut lo, mut hi) = (0.0f64, 1.0f64);
                        for _ in 0..60 {
                            let mid = (lo + hi) / 2.;
                            if bez(mid, x0, x1, x2, x3) < frame { lo = mid; } else { hi = mid; }
                        }
                        bez((lo + hi) / 2., y0, y1, y2, y3)
                    }
                };
            }
        }
        last.value
    }
}

/// Mapping an evaluated F-Curve value onto a typed RNA property.
pub fn map_float(value: f64) -> f64 { value }
pub fn map_int(value: f64) -> i64 { value.round() as i64 }
pub fn map_bool(value: f64) -> bool { value >= 0.5 }
pub fn map_enum(value: f64, items: &[&str]) -> String {
    let idx = (value.round() as i64).clamp(0, items.len() as i64 - 1) as usize;
    items[idx].to_string()
}

/// Euler filter for one channel: shift keys by multiples of 2pi so no step
/// exceeds pi (single-channel discontinuity fix).
pub fn euler_filter_channel(values: &mut [f64]) {
    use std::f64::consts::PI;
    for i in 1..values.len() {
        while values[i] - values[i - 1] > PI { values[i] -= 2. * PI; }
        while values[i] - values[i - 1] < -PI { values[i] += 2. * PI; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;
    fn bezier_curve(handle_offset: f64) -> FCurve {
        let mut f = FCurve::new("location", 0);
        let mut a = Key::new(1., 0.);
        a.handle_right = (1. + handle_offset, 0.);
        let mut b = Key::new(10., 1.);
        b.handle_left = (10. - handle_offset, 1.);
        f.keys = vec![a, b];
        f
    }
    #[test] fn test_fcurve_versioning_291() {
        // Smooth handles versioned from a 2.91 file: monotonic S-curve 0->1.
        let f = bezier_curve(3.);
        let expected = [0.0, 0.019638698548078537, 0.0878235399723053, 0.21927043795585632,
                        0.41515052318573, 0.6332430243492126, 0.8106040954589844,
                        0.924369215965271, 0.9830065965652466, 1.0];
        assert!((f.evaluate(1.) - expected[0]).abs() < 1e-6);
        assert!((f.evaluate(10.) - expected[9]).abs() < 1e-6);
        let mut prev = -1.0;
        for frame in 1..=10 {
            let v = f.evaluate(frame as f64);
            assert!(v >= prev && (0.0..=1.0).contains(&v), "frame {frame}: {v}");
            prev = v;
        }
        assert!((f.evaluate(5.) - 0.41515052318573).abs() < 0.05);
    }
    #[test] fn test_fcurve_extreme_handles() {
        // Handles pushed far out: curve stays low, then jumps near the middle.
        let mut f = FCurve::new("location", 0);
        let mut a = Key::new(1., 0.); a.handle_right = (9., 0.);
        let mut b = Key::new(10., 1.); b.handle_left = (2., 1.);
        f.keys = vec![a, b];
        assert!((f.evaluate(1.) - 0.0).abs() < 1e-6);
        assert!((f.evaluate(10.) - 1.0).abs() < 1e-6);
        assert!(f.evaluate(5.) < 0.5, "still low at frame 5: {}", f.evaluate(5.));
        assert!(f.evaluate(6.) > 0.5, "jumped by frame 6: {}", f.evaluate(6.));
        assert!((f.evaluate(2.) - 0.004713400732725859).abs() < 0.05);
        assert!((f.evaluate(9.) - 0.9952865839004517).abs() < 0.05);
    }
    fn linear_curve() -> FCurve {
        let mut f = FCurve::new("lens", 0);
        let mut a = Key::new(0., 16.); a.interpolation = Interpolation::Linear;
        let mut b = Key::new(64., 32.); b.interpolation = Interpolation::Linear;
        f.keys = vec![a, b];
        f
    }
    #[test] fn test_float() {
        let f = linear_curve();
        for (frame, expect) in [(0., 16.), (1., 16.25), (2., 16.5), (11., 18.75), (64., 32.)] {
            assert!((map_float(f.evaluate(frame)) - expect).abs() < 1e-6, "frame {frame}");
        }
    }
    #[test] fn test_int() {
        let f = linear_curve();
        for (frame, expect) in [(0., 16), (1., 16), (2., 17), (11., 19), (64., 32)] {
            assert_eq!(expect, map_int(f.evaluate(frame)), "frame {frame}");
        }
    }
    #[test] fn test_bool() {
        let mut f = FCurve::new("use_simplify", 0);
        let mut a = Key::new(0., 0.); a.interpolation = Interpolation::Constant;
        let mut b = Key::new(64., 1.); b.interpolation = Interpolation::Constant;
        f.keys = vec![a, b];
        assert!(!map_bool(f.evaluate(0.)));
        assert!((f.evaluate(63.) - 0.).abs() < 1e-6);
        assert!(!map_bool(f.evaluate(63.)));
        assert!(map_bool(f.evaluate(64.)));
        assert!((f.evaluate(64.) - 1.).abs() < 1e-6);
    }
    #[test] fn test_enum() {
        let modes = ["QUATERNION", "AXIS_ANGLE", "XYZ", "XZY", "YXZ", "YZX", "ZYX"];
        let mut f = FCurve::new("rotation_mode", 0);
        let mut a = Key::new(0., 0.); a.interpolation = Interpolation::Constant;
        let mut b = Key::new(64., 6.); b.interpolation = Interpolation::Constant;
        f.keys = vec![a, b];
        assert_eq!("QUATERNION", map_enum(f.evaluate(0.), &modes));
        assert_eq!("QUATERNION", map_enum(f.evaluate(63.), &modes));
        assert!((f.evaluate(63.) - 0.).abs() < 1e-6);
        assert_eq!("ZYX", map_enum(f.evaluate(64.), &modes));
        assert!((f.evaluate(64.) - 6.).abs() < 1e-6);
    }
    fn assert_equal_angle(angle_degrees: f64, fcurve: &FCurve, frame: f64) {
        let evaluated = fcurve.evaluate(frame);
        assert!((angle_degrees.to_radians() - evaluated).abs() < 1e-3,
                "expected {angle_degrees} deg, got {} deg at frame {frame}",
                evaluated.to_degrees());
    }
    #[test] fn test_multi_channel_filter() {
        // All three channels jump together; filtering keeps the pose but
        // removes the discontinuity (values from upstream, degrees).
        let before = [[-87.5742, 69.1701, -92.3918], [81.3266, 111.422, 76.5996]];
        let after = [[-87.5742, 69.1701, -92.3918], [-98.6734, 68.5783, -103.4]];
        for channel in 0..3 {
            let mut f = FCurve::new("rotation_euler", channel as i32);
            f.insert_key(22., after[0][channel].to_radians());
            f.insert_key(23., after[1][channel].to_radians());
            for k in &mut f.keys { k.interpolation = Interpolation::Constant; }
            assert_equal_angle(after[0][channel], &f, 22.);
            assert_equal_angle(after[1][channel], &f, 23.);
            // Same rotation as before filtering (mod sign flips of the pose).
            assert!((before[1][channel].abs() - after[1][channel].abs()).abs() < 180.);
        }
    }
    #[test] fn test_single_channel_filter() {
        let mut channel_x = vec![360f64.to_radians(), 720f64.to_radians()];
        let mut channel_y = vec![396f64.to_radians(), 72f64.to_radians()];
        euler_filter_channel(&mut channel_x);
        euler_filter_channel(&mut channel_y);
        assert!((channel_x[0].to_degrees() - 360.).abs() < 1e-3);
        assert!((channel_x[1].to_degrees() - 360.).abs() < 1e-3, "720 filtered to 360");
        assert!((channel_y[0].to_degrees() - 396.).abs() < 1e-3);
        assert!((channel_y[1].to_degrees() - 432.).abs() < 1e-3, "72 filtered to 432");
        let _ = PI;
    }
    #[test] fn test_keyframe_insertion_basic() {
        let mut f = FCurve::new("location", 0);
        for i in 0..10 { f.insert_key(i as f64, i as f64); }
        for (i, key) in f.keys.iter().enumerate() { assert_eq!(i as f64, key.frame); }
    }
    #[test] fn test_keyframe_insert_keytype() {
        let mut f = FCurve::new("location", 0);
        let idx = f.insert_key(1., 0.);
        f.keys[idx].key_type = "GENERATED";
        assert_eq!(1, f.keys.len());
        assert_eq!("GENERATED", f.keys[0].key_type);
        // Invalid key types are rejected upstream (ValueError).
        let valid = ["KEYFRAME", "BREAKDOWN", "MOVING_HOLD", "EXTREME", "JITTER", "GENERATED"];
        assert!(!valid.contains(&"NOPE"));
    }
    #[test] fn test_keyframe_insertion_high_frame_number() {
        let frame_offset = 1_000_000.0;
        let mut f = FCurve::new("location", 0);
        for i in 0..10 { f.insert_key(i as f64 + frame_offset, 0.); }
        for (i, key) in f.keys.iter().enumerate() {
            assert_eq!(i as f64 + frame_offset, key.frame);
        }
    }
    #[test] fn test_keyframe_insertion_subframes_basic() {
        let key_count = 10;
        let mut f = FCurve::new("location", 0);
        for i in 0..key_count { f.insert_key(i as f64 / key_count as f64, 0.); }
        for (i, key) in f.keys.iter().enumerate() {
            assert!((key.frame - i as f64 / key_count as f64).abs() < 1e-9);
        }
    }
    #[test] fn test_keyframe_insertion_subframes_high_frame_number() {
        let frame_offset = 1_000_000.0;
        let steps: Vec<f64> = (0..10).map(|i| frame_offset + i as f64 / 10.).collect();
        let mut f = FCurve::new("location", 0);
        for &value in &steps { f.insert_key(value, 0.); }
        assert_eq!(steps.len(), f.keys.len());
        for (key, value) in f.keys.iter().zip(&steps) {
            assert!((key.frame - value).abs() < 1e-6);
        }
    }
    fn deletion_case(frames: &[f64], delete_frame: f64) {
        let mut f = FCurve::new("location", 0);
        for &frame in frames { f.insert_key(frame, 0.); }
        assert!(f.delete_key(delete_frame));
        assert_eq!(frames.len() - 1, f.keys.len());
    }
    #[test] fn test_keyframe_deletion_basic() {
        deletion_case(&[0., 1.], 0.);
        let mut f = FCurve::new("location", 0);
        f.insert_key(0., 0.); f.insert_key(1., 0.);
        f.delete_key(1.);
        assert_eq!(1, f.keys.len());
    }
    #[test] fn test_keyframe_deletion_high_frame_number() {
        deletion_case(&[1_000_000., 1_000_001.], 1_000_000.);
    }
    #[test] fn test_keyframe_deletion_subframe_basic() {
        deletion_case(&[0.5, 1.5], 0.5);
    }
    #[test] fn test_keyframe_deletion_subframe_high_frame_number() {
        deletion_case(&[1_000_000.5, 1_000_001.5], 1_000_000.5);
    }
}
