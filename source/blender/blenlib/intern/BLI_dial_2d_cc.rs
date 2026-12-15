//! Rust port of upstream Blender file `source/blender/blenlib/intern/BLI_dial_2d.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/BLI_dial_2d.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 99;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Dial implementation: track pointer direction relative to the first
//! direction past the threshold, unwrapping the ±π discontinuity by
//! counting full rotations when the angle sign flips beyond ±π/2.

#[derive(Clone, Copy, Debug, Default)]
pub struct Dial {
    center: [f32; 2],
    threshold_squared: f32,
    initial_direction: [f32; 2],
    last_angle: f32,
    rotations: i32,
    initialized: bool,
}

/// `BLI_dial_init`.
pub fn bli_dial_init(start_position: [f32; 2], threshold: f32) -> Dial {
    Dial {
        center: start_position,
        threshold_squared: threshold * threshold,
        ..Dial::default()
    }
}

/// `BLI_dial_free`.
pub fn bli_dial_free(dial: Dial) {
    drop(dial);
}

/// `BLI_dial_angle`.
pub fn bli_dial_angle(dial: &mut Dial, current_position: [f32; 2]) -> f32 {
    let mut current_direction = [
        current_position[0] - dial.center[0],
        current_position[1] - dial.center[1],
    ];
    // Only update with enough precision: pointer far enough from center.
    if current_direction[0] * current_direction[0]
        + current_direction[1] * current_direction[1]
        > dial.threshold_squared
    {
        let len = (current_direction[0] * current_direction[0]
            + current_direction[1] * current_direction[1])
            .sqrt();
        current_direction = [current_direction[0] / len, current_direction[1] / len];
        if !dial.initialized {
            dial.initial_direction = current_direction;
            dial.initialized = true;
        }
        let cosval = current_direction[0] * dial.initial_direction[0]
            + current_direction[1] * dial.initial_direction[1];
        let sinval = current_direction[0] * dial.initial_direction[1]
            - current_direction[1] * dial.initial_direction[0];
        let angle = sinval.atan2(cosval);
        // Sign change past ±π/2 means we crossed the ±π boundary.
        if angle * dial.last_angle < 0.0
            && dial.last_angle.abs() > std::f32::consts::FRAC_PI_2
        {
            if dial.last_angle < 0.0 {
                dial.rotations -= 1;
            } else {
                dial.rotations += 1;
            }
        }
        dial.last_angle = angle;
        return angle + 2.0 * std::f32::consts::PI * dial.rotations as f32;
    }
    dial.last_angle
}

impl Dial {
    pub fn new(start_position: [f32; 2], threshold: f32) -> Self {
        bli_dial_init(start_position, threshold)
    }
    pub fn angle(&mut self, current_position: [f32; 2]) -> f32 {
        bli_dial_angle(self, current_position)
    }
    pub fn rotations(&self) -> i32 {
        self.rotations
    }
    pub fn is_initialized(&self) -> bool {
        self.initialized
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quarter_turns_and_threshold() {
        let mut dial = bli_dial_init([10.0, 10.0], 1.0);
        assert_eq!(bli_dial_angle(&mut dial, [10.5, 10.0]), 0.0); // inside
        assert!(!dial.is_initialized());
        assert_eq!(bli_dial_angle(&mut dial, [12.0, 10.0]), 0.0); // reference +X
        // Clockwise (toward -Y in math coords) gives positive angle with
        // upstream's cross(current, initial) convention.
        let a = bli_dial_angle(&mut dial, [10.0, 8.0]);
        assert!((a - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
        // Back inside the threshold: last angle, no rotation term.
        assert_eq!(bli_dial_angle(&mut dial, [10.0, 10.0]), a);
        bli_dial_free(dial);
    }
    #[test]
    fn two_full_turns() {
        let mut dial = Dial::new([0.0, 0.0], 0.1);
        let mut last = 0.0;
        for step in 0..=32 {
            let a = -(step as f32) * std::f32::consts::PI / 8.0; // clockwise
            last = dial.angle([a.cos(), a.sin()]);
        }
        assert!((last - 4.0 * std::f32::consts::PI).abs() < 1e-4, "last={last}");
        assert_eq!(dial.rotations(), 2);
    }
}
