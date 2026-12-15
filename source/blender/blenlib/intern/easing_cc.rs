//! Rust port of upstream Blender file `source/blender/blenlib/intern/easing.cc`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Robert Penner's easing equations: (time, begin, change, duration).

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/easing.cc";
pub const ORIGINAL_LINES: u32 = 365;
pub const STATUS: &str = "written";

use std::f32::consts::{FRAC_PI_2, PI};

pub fn back_ease_in(time: f32, begin: f32, change: f32, duration: f32, overshoot: f32) -> f32 {
    let t = time / duration;
    change * t * t * ((overshoot + 1.0) * t - overshoot) + begin
}
pub fn back_ease_out(time: f32, begin: f32, change: f32, duration: f32, overshoot: f32) -> f32 {
    let t = time / duration - 1.0;
    change * (t * t * ((overshoot + 1.0) * t + overshoot) + 1.0) + begin
}
pub fn back_ease_in_out(time: f32, begin: f32, change: f32, duration: f32, overshoot: f32) -> f32 {
    let s = overshoot * 1.525;
    let t = time / (duration / 2.0);
    if t < 1.0 { change / 2.0 * (t * t * ((s + 1.0) * t - s)) + begin }
    else { let t = t - 2.0; change / 2.0 * (t * t * ((s + 1.0) * t + s) + 2.0) + begin }
}
pub fn bounce_ease_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    let mut t = time / duration;
    if t < 1.0 / 2.75 { change * (7.5625 * t * t) + begin }
    else if t < 2.0 / 2.75 { t -= 1.5 / 2.75; change * (7.5625 * t * t + 0.75) + begin }
    else if t < 2.5 / 2.75 { t -= 2.25 / 2.75; change * (7.5625 * t * t + 0.9375) + begin }
    else { t -= 2.625 / 2.75; change * (7.5625 * t * t + 0.984_375) + begin }
}
pub fn bounce_ease_in(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    change - bounce_ease_out(duration - time, 0.0, change, duration) + begin
}
pub fn bounce_ease_in_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    if time < duration / 2.0 { bounce_ease_in(time * 2.0, 0.0, change, duration) * 0.5 + begin }
    else { bounce_ease_out(time * 2.0 - duration, 0.0, change, duration) * 0.5 + change * 0.5 + begin }
}
fn elastic_blend(time: f32, change: f32, duration: f32, amplitude: f32, s: f32, mut f: f32) -> f32 {
    if change != 0.0 {
        let t = s.abs();
        f = if amplitude != 0.0 { f * amplitude / change.abs() } else { 0.0 };
        if (time * duration).abs() < t {
            let l = (time * duration).abs() / t;
            f = f * l + (1.0 - l);
        }
    }
    f
}
fn elastic_params(time: f32, change: f32, duration: f32, amplitude: f32, period: f32)
    -> (f32, f32, f32) {
    if amplitude == 0.0 || amplitude < change.abs() {
        let s = period / 4.0;
        (change, s, elastic_blend(time, change, duration, amplitude, s, 1.0))
    } else {
        (amplitude, period / (2.0 * PI) * (change / amplitude).asin(), 1.0)
    }
}
pub fn elastic_ease_in(time: f32, begin: f32, change: f32, duration: f32, amplitude: f32, period: f32) -> f32 {
    if time == 0.0 { return begin; }
    let t = time / duration;
    if t == 1.0 { return begin + change; }
    let t = t - 1.0;
    let period = if period == 0.0 { duration * 0.3 } else { period };
    let (a, s, f) = elastic_params(t, change, duration, amplitude, period);
    -f * (a * 2f32.powf(10.0 * t) * ((t * duration - s) * (2.0 * PI) / period).sin()) + begin
}
pub fn elastic_ease_out(time: f32, begin: f32, change: f32, duration: f32, amplitude: f32, period: f32) -> f32 {
    if time == 0.0 { return begin; }
    let t = time / duration;
    if t == 1.0 { return begin + change; }
    let t = -t;
    let period = if period == 0.0 { duration * 0.3 } else { period };
    let (a, s, f) = elastic_params(t, change, duration, amplitude, period);
    f * (a * 2f32.powf(10.0 * t) * ((t * duration - s) * (2.0 * PI) / period).sin()) + change + begin
}
pub fn elastic_ease_in_out(time: f32, begin: f32, change: f32, duration: f32, amplitude: f32, period: f32) -> f32 {
    if time == 0.0 { return begin; }
    let t = time / (duration / 2.0);
    if t == 2.0 { return begin + change; }
    let t = t - 1.0;
    let period = if period == 0.0 { duration * (0.3 * 1.5) } else { period };
    let (a, s, f) = elastic_params(t, change, duration, amplitude, period);
    if t < 0.0 {
        -0.5 * f * (a * 2f32.powf(10.0 * t) * ((t * duration - s) * (2.0 * PI) / period).sin()) + begin
    } else {
        let t = -t;
        0.5 * f * (a * 2f32.powf(10.0 * t) * ((t * duration - s) * (2.0 * PI) / period).sin()) + change + begin
    }
}
const POW_MIN: f32 = 0.000_976_562_5;
const POW_SCALE: f32 = 1.0 / (1.0 - POW_MIN);
pub fn expo_ease_in(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    if time == 0.0 { return begin; }
    change * (2f32.powf(10.0 * (time / duration - 1.0)) - POW_MIN) * POW_SCALE + begin
}
pub fn expo_ease_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    if time == 0.0 { return begin; }
    change * (1.0 - (2f32.powf(-10.0 * time / duration) - POW_MIN) * POW_SCALE) + begin
}
pub fn expo_ease_in_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    let (dh, ch) = (duration / 2.0, change / 2.0);
    if time <= dh { expo_ease_in(time, begin, ch, dh) }
    else { expo_ease_out(time - dh, begin + ch, ch, dh) }
}
pub fn linear_ease(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    change * time / duration + begin
}

pub fn quad_ease_in(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    let t = time / duration; change * t * t + begin
}
pub fn quad_ease_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    let t = time / duration; -change * t * (t - 2.0) + begin
}
pub fn quad_ease_in_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    let t = time / (duration / 2.0);
    if t < 1.0 { change / 2.0 * t * t + begin }
    else { let t = t - 1.0; -change / 2.0 * (t * (t - 2.0) - 1.0) + begin }
}

pub fn cubic_ease_in(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    let t = time / duration; change * t * t * t + begin
}
pub fn cubic_ease_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    let t = time / duration - 1.0; change * (t * t * t + 1.0) + begin
}
pub fn cubic_ease_in_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    let t = time / (duration / 2.0);
    if t < 1.0 { change / 2.0 * t * t * t + begin }
    else { let t = t - 2.0; change / 2.0 * (t * t * t + 2.0) + begin }
}

pub fn quart_ease_in(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    let t = time / duration; change * t * t * t * t + begin
}
pub fn quart_ease_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    let t = time / duration - 1.0; -change * (t * t * t * t - 1.0) + begin
}
pub fn quart_ease_in_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    let t = time / (duration / 2.0);
    if t < 1.0 { change / 2.0 * t * t * t * t + begin }
    else { let t = t - 2.0; -change / 2.0 * (t * t * t * t - 2.0) + begin }
}

pub fn quint_ease_in(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    let t = time / duration; change * t * t * t * t * t + begin
}
pub fn quint_ease_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    let t = time / duration - 1.0; change * (t * t * t * t * t + 1.0) + begin
}
pub fn quint_ease_in_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    let t = time / (duration / 2.0);
    if t < 1.0 { change / 2.0 * t * t * t * t * t + begin }
    else { let t = t - 2.0; change / 2.0 * (t * t * t * t * t + 2.0) + begin }
}

pub fn circ_ease_in(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    let t = time / duration; -change * ((1.0 - t * t).sqrt() - 1.0) + begin
}
pub fn circ_ease_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    let t = time / duration - 1.0; change * (1.0 - t * t).sqrt() + begin
}
pub fn circ_ease_in_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    let t = time / (duration / 2.0);
    if t < 1.0 { -change / 2.0 * ((1.0 - t * t).sqrt() - 1.0) + begin }
    else { let t = t - 2.0; change / 2.0 * ((1.0 - t * t).sqrt() + 1.0) + begin }
}
pub fn sine_ease_in(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    -change * (time / duration * FRAC_PI_2).cos() + change + begin
}
pub fn sine_ease_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    change * (time / duration * FRAC_PI_2).sin() + begin
}
pub fn sine_ease_in_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    -change / 2.0 * ((PI * time / duration).cos() - 1.0) + begin
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn endpoints() {
        let fns: &[fn(f32, f32, f32, f32) -> f32] = &[
            bounce_ease_out, bounce_ease_in, bounce_ease_in_out, circ_ease_in, circ_ease_out,
            circ_ease_in_out, cubic_ease_in, cubic_ease_out, cubic_ease_in_out, expo_ease_in,
            expo_ease_out, expo_ease_in_out, linear_ease, quad_ease_in, quad_ease_out,
            quad_ease_in_out, quart_ease_in, quart_ease_out, quart_ease_in_out, quint_ease_in,
            quint_ease_out, quint_ease_in_out, sine_ease_in, sine_ease_out, sine_ease_in_out,
        ];
        for f in fns {
            assert!((f(0.0, 2.0, 10.0, 4.0) - 2.0).abs() < 1e-4);
            assert!((f(4.0, 2.0, 10.0, 4.0) - 12.0).abs() < 1e-4);
        }
        for f in [back_ease_in, back_ease_out, back_ease_in_out] {
            assert!((f(0.0, 2.0, 10.0, 4.0, 1.7) - 2.0).abs() < 1e-4);
            assert!((f(4.0, 2.0, 10.0, 4.0, 1.7) - 12.0).abs() < 1e-4);
        }
        for f in [elastic_ease_in, elastic_ease_out, elastic_ease_in_out] {
            assert_eq!(f(0.0, 2.0, 10.0, 4.0, 0.0, 0.0), 2.0);
            assert_eq!(f(4.0, 2.0, 10.0, 4.0, 0.0, 0.0), 12.0);
        }
        assert_eq!(linear_ease(1.0, 0.0, 10.0, 4.0), 2.5);
    }
}
