//! Rust port of upstream Blender file `source/blender/blenlib/BLI_dial_2d.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_dial_2d.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 45;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Rotation dial, like an old rotary phone: initialized with a center
//! and a distance threshold; once the pointer moves past the threshold
//! its direction becomes the reference, and subsequent positions report
//! the accumulated angle from that reference (including full turns).
//! Implementation is in the `intern/BLI_dial_2d.cc` port; the same logic
//! is provided here so the header port stands alone.

#[derive(Clone, Copy, Debug)]
pub struct Dial {
    center: [f32; 2],
    threshold_squared: f32,
    initial_direction: [f32; 2],
    last_angle: f32,
    rotations: i32,
    initialized: bool,
}

impl Dial {
    /// `BLI_dial_init`.
    pub fn new(start_position: [f32; 2], threshold: f32) -> Self {
        Self {
            center: start_position,
            threshold_squared: threshold * threshold,
            initial_direction: [0.0, 0.0],
            last_angle: 0.0,
            rotations: 0,
            initialized: false,
        }
    }
    /// Accumulated angle for `current_position` (`BLI_dial_angle`).
    /// Positions within the threshold return the last angle unchanged
    /// (without the full-turns term, as upstream).
    pub fn angle(&mut self, current_position: [f32; 2]) -> f32 {
        let mut dir = [
            current_position[0] - self.center[0],
            current_position[1] - self.center[1],
        ];
        let len_sq = dir[0] * dir[0] + dir[1] * dir[1];
        if len_sq > self.threshold_squared {
            let len = len_sq.sqrt();
            dir = [dir[0] / len, dir[1] / len];
            if !self.initialized {
                self.initial_direction = dir;
                self.initialized = true;
            }
            let cosval = dir[0] * self.initial_direction[0]
                + dir[1] * self.initial_direction[1];
            // cross_v2v2(current, initial)
            let sinval = dir[0] * self.initial_direction[1]
                - dir[1] * self.initial_direction[0];
            let angle = sinval.atan2(cosval);
            if angle * self.last_angle < 0.0
                && self.last_angle.abs() > std::f32::consts::FRAC_PI_2
            {
                if self.last_angle < 0.0 {
                    self.rotations -= 1;
                } else {
                    self.rotations += 1;
                }
            }
            self.last_angle = angle;
            return angle + 2.0 * std::f32::consts::PI * self.rotations as f32;
        }
        self.last_angle
    }
    pub fn rotations(&self) -> i32 {
        self.rotations
    }
}

pub fn bli_dial_init(start_position: [f32; 2], threshold: f32) -> Dial {
    Dial::new(start_position, threshold)
}
pub fn bli_dial_angle(dial: &mut Dial, current_position: [f32; 2]) -> f32 {
    dial.angle(current_position)
}
/// `BLI_dial_free`.
pub fn bli_dial_free(dial: Dial) {
    drop(dial);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accumulates_turns() {
        let mut dial = bli_dial_init([0.0, 0.0], 0.5);
        // Within threshold: no initialization, angle 0.
        assert_eq!(bli_dial_angle(&mut dial, [0.1, 0.0]), 0.0);
        // Reference direction +X, then rotate counterclockwise in steps.
        // Note upstream's cross(current, initial) sign: CCW motion gives
        // negative angles.
        let mut last = 0.0;
        for step in 0..=16 {
            let a = step as f32 * std::f32::consts::PI / 8.0;
            last = bli_dial_angle(&mut dial, [a.cos(), a.sin()]);
        }
        assert!((last + 2.0 * std::f32::consts::PI).abs() < 1e-5, "last={last}");
        bli_dial_free(dial);
    }
}
