//! Rust conversion of upstream Blender file
//! `source/blender/blenlib/BLI_math_rotation_legacy.hh` (upstream
//! commit 7d892b4e): the two legacy axis-rotation helpers in namespace
//! `blender::math`.
//!
//! Upstream the header only declares them (definitions live in
//! `intern/math_rotation.cc`, built on the axis-angle matrix code);
//! the bodies below implement the same rotations directly with
//! Rodrigues' formula, which is the same rotation the upstream
//! matrix path computes. `float3` (from `BLI_math_vector_types.hh`, a
//! sibling conversion unit) is a local array alias until the tree is
//! wired into modules.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_math_rotation_legacy.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 29;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Upstream `float3`.
pub type Float3 = [f32; 3];

fn dot(a: Float3, b: Float3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: Float3, b: Float3) -> Float3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn add(a: Float3, b: Float3) -> Float3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: Float3, b: Float3) -> Float3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale(a: Float3, s: f32) -> Float3 {
    [a[0] * s, a[1] * s, a[2] * s]
}

/// Rodrigues rotation of `v` around unit-length `axis` by `angle`
/// radians: the component along the axis is kept, the perpendicular
/// component is rotated in its plane.
fn rotate_around_unit_axis(v: Float3, axis: Float3, angle: f32) -> Float3 {
    let along = scale(axis, dot(v, axis));
    let perp = sub(v, along);
    add(
        along,
        add(
            scale(perp, angle.cos()),
            scale(cross(axis, perp), angle.sin()),
        ),
    )
}

/// `blender::math::rotate_direction_around_axis`: rotate the
/// unit-length `direction` around the unit-length `axis` by `angle`
/// radians. A zero angle or a (near-)zero direction is returned
/// unchanged, as upstream.
pub fn rotate_direction_around_axis(direction: Float3, axis: Float3, angle: f32) -> Float3 {
    debug_assert!((dot(axis, axis) - 1.0).abs() < 1e-4, "axis must be unit length");
    if angle == 0.0 || dot(direction, direction) <= f32::EPSILON * f32::EPSILON {
        return direction;
    }
    debug_assert!(
        (dot(direction, direction) - 1.0).abs() < 1e-4,
        "direction must be unit length"
    );
    rotate_around_unit_axis(direction, axis, angle)
}

/// `blender::math::rotate_around_axis`: rotate any arbitrary `vector`
/// around the `center` position, with a unit-length `axis` and the
/// specified `angle` in radians.
pub fn rotate_around_axis(vector: Float3, center: Float3, axis: Float3, angle: f32) -> Float3 {
    debug_assert!((dot(axis, axis) - 1.0).abs() < 1e-4, "axis must be unit length");
    add(
        rotate_around_unit_axis(sub(vector, center), axis, angle),
        center,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::f32::consts::{FRAC_PI_2, PI};

    fn assert_close(a: Float3, b: Float3) {
        for i in 0..3 {
            assert!((a[i] - b[i]).abs() < 1e-6, "{a:?} != {b:?}");
        }
    }

    #[test]
    fn direction_quarter_turn_around_z() {
        // +X rotated +90 degrees around +Z (right-handed) is +Y.
        assert_close(
            rotate_direction_around_axis([1.0, 0.0, 0.0], [0.0, 0.0, 1.0], FRAC_PI_2),
            [0.0, 1.0, 0.0],
        );
        // Half turn around +Y flips +X to -X, keeps Y.
        assert_close(
            rotate_direction_around_axis([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], PI),
            [-1.0, 0.0, 0.0],
        );
        // Direction parallel to the axis is unchanged.
        assert_close(
            rotate_direction_around_axis([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], 1.23),
            [0.0, 0.0, 1.0],
        );
    }

    #[test]
    fn direction_zero_angle_and_zero_vector() {
        assert_eq!(
            rotate_direction_around_axis([1.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.0),
            [1.0, 0.0, 0.0]
        );
        assert_eq!(
            rotate_direction_around_axis([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 1.0),
            [0.0, 0.0, 0.0]
        );
    }

    #[test]
    fn around_center() {
        // Point at center + (1,0,0), quarter turn around Z through the
        // center, lands at center + (0,1,0); length is preserved for
        // non-unit offsets.
        assert_close(
            rotate_around_axis([2.0, 1.0, 0.0], [1.0, 1.0, 0.0], [0.0, 0.0, 1.0], FRAC_PI_2),
            [1.0, 2.0, 0.0],
        );
        assert_close(
            rotate_around_axis([3.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 1.0, 0.0], PI),
            [-3.0, 0.0, 0.0],
        );
        // The center itself does not move.
        assert_close(
            rotate_around_axis([1.0, 2.0, 3.0], [1.0, 2.0, 3.0], [0.0, 0.0, 1.0], 0.7),
            [1.0, 2.0, 3.0],
        );
    }
}
