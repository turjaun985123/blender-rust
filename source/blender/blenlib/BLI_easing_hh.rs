//! Rust port of upstream Blender file `source/blender/blenlib/BLI_easing.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_easing.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 51;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

//! Robert Penner easing equations. Each takes `time`, `begin`, `change`
//! and `duration` (plus overshoot/amplitude/period where applicable)
//! and returns the eased value. The definitions live in
//! `intern/easing.cc`, not in this batch; these are the canonical
//! Penner formulas the header declares, hence written-partial.

use std::f32::consts::PI;

// Back
pub fn bli_easing_back_ease_in(time: f32, begin: f32, change: f32, duration: f32, overshoot: f32) -> f32 {
    let t = time / duration;
    change * t * t * ((overshoot + 1.0) * t - overshoot) + begin
}
pub fn bli_easing_back_ease_out(time: f32, begin: f32, change: f32, duration: f32, overshoot: f32) -> f32 {
    let t = time / duration - 1.0;
    change * (t * t * ((overshoot + 1.0) * t + overshoot) + 1.0) + begin
}
pub fn bli_easing_back_ease_in_out(time: f32, begin: f32, change: f32, duration: f32, overshoot: f32) -> f32 {
    let s = overshoot * 1.525;
    let t = time / (duration / 2.0);
    if t < 1.0 {
        change / 2.0 * (t * t * ((s + 1.0) * t - s)) + begin
    } else {
        let t = t - 2.0;
        change / 2.0 * (t * t * ((s + 1.0) * t + s) + 2.0) + begin
    }
}

// Bounce
pub fn bli_easing_bounce_ease_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    let t = time / duration;
    if t < 1.0 / 2.75 {
        change * (7.5625 * t * t) + begin
    } else if t < 2.0 / 2.75 {
        let t = t - 1.5 / 2.75;
        change * (7.5625 * t * t + 0.75) + begin
    } else if t < 2.5 / 2.75 {
        let t = t - 2.25 / 2.75;
        change * (7.5625 * t * t + 0.9375) + begin
    } else {
        let t = t - 2.625 / 2.75;
        change * (7.5625 * t * t + 0.984375) + begin
    }
}
pub fn bli_easing_bounce_ease_in(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    change - bli_easing_bounce_ease_out(duration - time, 0.0, change, duration) + begin
}
pub fn bli_easing_bounce_ease_in_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    if time < duration / 2.0 {
        bli_easing_bounce_ease_in(time * 2.0, 0.0, change, duration) * 0.5 + begin
    } else {
        bli_easing_bounce_ease_out(time * 2.0 - duration, 0.0, change, duration) * 0.5
            + change * 0.5
            + begin
    }
}

// Circ
pub fn bli_easing_circ_ease_in(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    let t = time / duration;
    -change * ((1.0 - t * t).sqrt() - 1.0) + begin
}
pub fn bli_easing_circ_ease_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    let t = time / duration - 1.0;
    change * (1.0 - t * t).sqrt() + begin
}
pub fn bli_easing_circ_ease_in_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    let t = time / (duration / 2.0);
    if t < 1.0 {
        -change / 2.0 * ((1.0 - t * t).sqrt() - 1.0) + begin
    } else {
        let t = t - 2.0;
        change / 2.0 * ((1.0 - t * t).sqrt() + 1.0) + begin
    }
}

// Cubic
pub fn bli_easing_cubic_ease_in(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    let t = time / duration;
    change * t * t * t + begin
}
pub fn bli_easing_cubic_ease_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    let t = time / duration - 1.0;
    change * (t * t * t + 1.0) + begin
}
pub fn bli_easing_cubic_ease_in_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    let t = time / (duration / 2.0);
    if t < 1.0 {
        change / 2.0 * t * t * t + begin
    } else {
        let t = t - 2.0;
        change / 2.0 * (t * t * t + 2.0) + begin
    }
}

// Elastic
fn elastic_params(change: f32, duration: f32, amplitude: f32, period: f32, period_frac: f32) -> (f32, f32, f32) {
    let p = if period == 0.0 { duration * period_frac } else { period };
    if amplitude == 0.0 || amplitude < change.abs() {
        (change, p, p / 4.0)
    } else {
        (amplitude, p, p / (2.0 * PI) * (change / amplitude).asin())
    }
}
pub fn bli_easing_elastic_ease_in(
    time: f32,
    begin: f32,
    change: f32,
    duration: f32,
    amplitude: f32,
    period: f32,
) -> f32 {
    if time == 0.0 {
        return begin;
    }
    let t = time / duration;
    if t == 1.0 {
        return begin + change;
    }
    let (a, p, s) = elastic_params(change, duration, amplitude, period, 0.3);
    let t = t - 1.0;
    -(a * 2f32.powf(10.0 * t) * ((t * duration - s) * (2.0 * PI) / p).sin()) + begin
}
pub fn bli_easing_elastic_ease_out(
    time: f32,
    begin: f32,
    change: f32,
    duration: f32,
    amplitude: f32,
    period: f32,
) -> f32 {
    if time == 0.0 {
        return begin;
    }
    let t = time / duration;
    if t == 1.0 {
        return begin + change;
    }
    let (a, p, s) = elastic_params(change, duration, amplitude, period, 0.3);
    a * 2f32.powf(-10.0 * t) * ((t * duration - s) * (2.0 * PI) / p).sin() + change + begin
}
pub fn bli_easing_elastic_ease_in_out(
    time: f32,
    begin: f32,
    change: f32,
    duration: f32,
    amplitude: f32,
    period: f32,
) -> f32 {
    if time == 0.0 {
        return begin;
    }
    let t = time / (duration / 2.0);
    if t == 2.0 {
        return begin + change;
    }
    let (a, p, s) = elastic_params(change, duration, amplitude, period, 0.45);
    if t < 1.0 {
        let t = t - 1.0;
        -0.5 * (a * 2f32.powf(10.0 * t) * ((t * duration - s) * (2.0 * PI) / p).sin()) + begin
    } else {
        let t = t - 1.0;
        a * 2f32.powf(-10.0 * t) * ((t * duration - s) * (2.0 * PI) / p).sin() * 0.5
            + change
            + begin
    }
}

// Expo
pub fn bli_easing_expo_ease_in(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    if time == 0.0 {
        begin
    } else {
        change * 2f32.powf(10.0 * (time / duration - 1.0)) + begin
    }
}
pub fn bli_easing_expo_ease_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    if time == duration {
        begin + change
    } else {
        change * (-2f32.powf(-10.0 * time / duration) + 1.0) + begin
    }
}
pub fn bli_easing_expo_ease_in_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    if time == 0.0 {
        return begin;
    }
    if time == duration {
        return begin + change;
    }
    let t = time / (duration / 2.0);
    if t < 1.0 {
        change / 2.0 * 2f32.powf(10.0 * (t - 1.0)) + begin
    } else {
        change / 2.0 * (-2f32.powf(-10.0 * (t - 1.0)) + 2.0) + begin
    }
}

// Linear
pub fn bli_easing_linear_ease(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    change * time / duration + begin
}

// Quad
pub fn bli_easing_quad_ease_in(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    let t = time / duration;
    change * t * t + begin
}
pub fn bli_easing_quad_ease_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    let t = time / duration;
    -change * t * (t - 2.0) + begin
}
pub fn bli_easing_quad_ease_in_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    let t = time / (duration / 2.0);
    if t < 1.0 {
        change / 2.0 * t * t + begin
    } else {
        let t = t - 1.0;
        -change / 2.0 * (t * (t - 2.0) - 1.0) + begin
    }
}

// Quart
pub fn bli_easing_quart_ease_in(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    let t = time / duration;
    change * t * t * t * t + begin
}
pub fn bli_easing_quart_ease_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    let t = time / duration - 1.0;
    -change * (t * t * t * t - 1.0) + begin
}
pub fn bli_easing_quart_ease_in_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    let t = time / (duration / 2.0);
    if t < 1.0 {
        change / 2.0 * t * t * t * t + begin
    } else {
        let t = t - 2.0;
        -change / 2.0 * (t * t * t * t - 2.0) + begin
    }
}

// Quint
pub fn bli_easing_quint_ease_in(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    let t = time / duration;
    change * t * t * t * t * t + begin
}
pub fn bli_easing_quint_ease_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    let t = time / duration - 1.0;
    change * (t * t * t * t * t + 1.0) + begin
}
pub fn bli_easing_quint_ease_in_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    let t = time / (duration / 2.0);
    if t < 1.0 {
        change / 2.0 * t * t * t * t * t + begin
    } else {
        let t = t - 2.0;
        change / 2.0 * (t * t * t * t * t + 2.0) + begin
    }
}

// Sine
pub fn bli_easing_sine_ease_in(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    -change * (time / duration * (PI / 2.0)).cos() + change + begin
}
pub fn bli_easing_sine_ease_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    change * (time / duration * (PI / 2.0)).sin() + begin
}
pub fn bli_easing_sine_ease_in_out(time: f32, begin: f32, change: f32, duration: f32) -> f32 {
    -change / 2.0 * (PI * time / duration).cos() + change / 2.0 + begin
}

#[cfg(test)]
mod tests {
    use super::*;
    const B: f32 = 10.0;
    const C: f32 = 100.0;
    const D: f32 = 2.0;
    fn endpoints(f: impl Fn(f32) -> f32) {
        assert!((f(0.0) - B).abs() < 1e-4, "start {}", f(0.0));
        assert!((f(D) - (B + C)).abs() < 1e-3, "end {}", f(D));
    }
    #[test]
    fn all_endpoints() {
        endpoints(|t| bli_easing_back_ease_in(t, B, C, D, 1.70158));
        endpoints(|t| bli_easing_back_ease_out(t, B, C, D, 1.70158));
        endpoints(|t| bli_easing_back_ease_in_out(t, B, C, D, 1.70158));
        endpoints(|t| bli_easing_bounce_ease_out(t, B, C, D));
        endpoints(|t| bli_easing_bounce_ease_in(t, B, C, D));
        endpoints(|t| bli_easing_bounce_ease_in_out(t, B, C, D));
        endpoints(|t| bli_easing_circ_ease_in(t, B, C, D));
        endpoints(|t| bli_easing_circ_ease_out(t, B, C, D));
        endpoints(|t| bli_easing_circ_ease_in_out(t, B, C, D));
        endpoints(|t| bli_easing_cubic_ease_in(t, B, C, D));
        endpoints(|t| bli_easing_cubic_ease_out(t, B, C, D));
        endpoints(|t| bli_easing_cubic_ease_in_out(t, B, C, D));
        endpoints(|t| bli_easing_elastic_ease_in(t, B, C, D, 0.0, 0.0));
        endpoints(|t| bli_easing_elastic_ease_out(t, B, C, D, 0.0, 0.0));
        endpoints(|t| bli_easing_elastic_ease_in_out(t, B, C, D, 0.0, 0.0));
        endpoints(|t| bli_easing_expo_ease_in(t, B, C, D));
        endpoints(|t| bli_easing_expo_ease_out(t, B, C, D));
        endpoints(|t| bli_easing_expo_ease_in_out(t, B, C, D));
        endpoints(|t| bli_easing_linear_ease(t, B, C, D));
        endpoints(|t| bli_easing_quad_ease_in(t, B, C, D));
        endpoints(|t| bli_easing_quad_ease_out(t, B, C, D));
        endpoints(|t| bli_easing_quad_ease_in_out(t, B, C, D));
        endpoints(|t| bli_easing_quart_ease_in(t, B, C, D));
        endpoints(|t| bli_easing_quart_ease_out(t, B, C, D));
        endpoints(|t| bli_easing_quart_ease_in_out(t, B, C, D));
        endpoints(|t| bli_easing_quint_ease_in(t, B, C, D));
        endpoints(|t| bli_easing_quint_ease_out(t, B, C, D));
        endpoints(|t| bli_easing_quint_ease_in_out(t, B, C, D));
        endpoints(|t| bli_easing_sine_ease_in(t, B, C, D));
        endpoints(|t| bli_easing_sine_ease_out(t, B, C, D));
        endpoints(|t| bli_easing_sine_ease_in_out(t, B, C, D));
    }
    #[test]
    fn midpoints() {
        assert_eq!(bli_easing_linear_ease(1.0, B, C, D), 60.0);
        assert_eq!(bli_easing_quad_ease_in(1.0, B, C, D), 35.0);
        assert!((bli_easing_sine_ease_in_out(1.0, B, C, D) - 60.0).abs() < 1e-4);
        // Back ease-out overshoots past the end value.
        assert!(bli_easing_back_ease_out(1.4, B, C, D, 1.70158) > B + C);
    }
}
