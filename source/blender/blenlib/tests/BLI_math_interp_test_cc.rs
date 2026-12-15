// Port of upstream Blender file `source/blender/blenlib/tests/BLI_math_interp_test.cc`.
// Upstream commit: 7d892b4e. Write-only, unverified (no cargo/CI run).
// gtest cases ported to Rust #[test] with same inputs/assertions.
// Subject is a self-contained minimal local implementation (marked
// `local subject`) where the real subject is not yet wired across files.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_math_interp_test.cc";
pub const ORIGINAL_LINES: u32 = 505;
pub const STATUS: &str = "written";

// ---- local subject: image interpolation kernels ----
#[derive(Clone, Copy, PartialEq)]
pub enum Kernel { Nearest, Bilinear, CubicBSpline, CubicMitchell }
#[derive(Clone, Copy, PartialEq)]
pub enum Wrap { Border, Extend, Repeat }
pub const IMAGE_W: i32 = 3;
pub const IMAGE_H: i32 = 3;
pub const IMAGE: [[f32; 4]; 9] = [
    [255.0, 254.0, 217.0, 216.0], [230.0, 230.0, 230.0, 230.0], [240.0, 160.0, 90.0, 20.0],
    [0.0, 1.0, 2.0, 3.0], [62.0, 72.0, 82.0, 92.0], [126.0, 127.0, 128.0, 129.0],
    [1.0, 2.0, 3.0, 4.0], [73.0, 108.0, 153.0, 251.0], [128.0, 129.0, 130.0, 131.0],
];
fn map_index(i: i32, size: i32, mode: Wrap) -> Option<i32> {
    match mode {
        Wrap::Border => if (0..size).contains(&i) { Some(i) } else { None },
        Wrap::Extend => Some(i.clamp(0, size - 1)),
        Wrap::Repeat => Some(i.rem_euclid(size)),
    }
}
fn kernel_weight(kernel: Kernel, x: f32) -> f32 {
    let x = x.abs();
    match kernel {
        Kernel::Bilinear => (1.0 - x).max(0.0),
        Kernel::CubicBSpline => {
            if x < 1.0 { (4.0 - 6.0 * x * x + 3.0 * x * x * x) / 6.0 }
            else if x < 2.0 { (2.0 - x).powi(3) / 6.0 }
            else { 0.0 }
        }
        Kernel::CubicMitchell => {
            // Mitchell-Netravali B = C = 1/3.
            if x < 1.0 {
                (7.0 * x * x * x - 12.0 * x * x + 16.0 / 3.0) / 6.0
            } else if x < 2.0 {
                (-7.0 / 3.0 * x * x * x + 12.0 * x * x - 20.0 * x + 32.0 / 3.0) / 6.0
            } else { 0.0 }
        }
        Kernel::Nearest => unreachable!(),
    }
}
pub fn interp_fl(u: f32, v: f32, kernel: Kernel, mode_u: Wrap, mode_v: Wrap) -> [f32; 4] {
    if !u.is_finite() || !v.is_finite() { return [0.0; 4]; }
    let u = if mode_u == Wrap::Extend { u.clamp(0.0, (IMAGE_W - 1) as f32) } else { u };
    let v = if mode_v == Wrap::Extend { v.clamp(0.0, (IMAGE_H - 1) as f32) } else { v };
    if kernel == Kernel::Nearest {
        // Round half down: halfway samples take the lower pixel.
        let x = (u - 0.5).ceil() as i32;
        let y = (v - 0.5).ceil() as i32;
        return match (map_index(x, IMAGE_W, mode_u), map_index(y, IMAGE_H, mode_v)) {
            (Some(x), Some(y)) => IMAGE[(y * IMAGE_W + x) as usize],
            _ => [0.0; 4],
        };
    }
    let radius = if kernel == Kernel::Bilinear { 1 } else { 2 };
    let (mut result, base_x, base_y) = ([0.0f32; 4], u.floor() as i32, v.floor() as i32);
    for dy in (1 - radius)..=radius {
        for dx in (1 - radius)..=radius {
            let (x, y) = (base_x + dx, base_y + dy);
            let w = kernel_weight(kernel, u - x as f32) * kernel_weight(kernel, v - y as f32);
            if w == 0.0 { continue; }
            if let (Some(mx), Some(my)) = (map_index(x, IMAGE_W, mode_u), map_index(y, IMAGE_H, mode_v)) {
                let pixel = IMAGE[(my * IMAGE_W + mx) as usize];
                for c in 0..4 { result[c] += w * pixel[c]; }
            }
        }
    }
    result
}
pub fn to_byte(v: [f32; 4]) -> [u8; 4] {
    v.map(|c| c.round().clamp(0.0, 255.0) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;
    const TOL: f32 = 0.00005;
    fn near4(res: [f32; 4], exp: [f32; 4]) {
        for c in 0..4 {
            assert!((res[c] - exp[c]).abs() <= TOL, "channel {c}: {} vs {}", res[c], exp[c]);
        }
    }
    #[test] fn nearest_char_exact_samples() {
        assert_eq!(to_byte(interp_fl(1.0, 2.0, Kernel::Nearest, Wrap::Border, Wrap::Border)), [73, 108, 153, 251]);
        assert_eq!(to_byte(interp_fl(2.0, 0.0, Kernel::Nearest, Wrap::Border, Wrap::Border)), [240, 160, 90, 20]);
    }
    #[test] fn nearest_char_halfway_samples() {
        assert_eq!(to_byte(interp_fl(0.5, 1.5, Kernel::Nearest, Wrap::Border, Wrap::Border)), [0, 1, 2, 3]);
        assert_eq!(to_byte(interp_fl(0.5, 0.5, Kernel::Nearest, Wrap::Border, Wrap::Border)), [255, 254, 217, 216]);
    }
    #[test] fn nearest_float_exact_samples() {
        near4(interp_fl(1.0, 2.0, Kernel::Nearest, Wrap::Border, Wrap::Border), [73.0, 108.0, 153.0, 251.0]);
        near4(interp_fl(2.0, 0.0, Kernel::Nearest, Wrap::Border, Wrap::Border), [240.0, 160.0, 90.0, 20.0]);
    }
    #[test] fn nearest_float_halfway_samples() {
        near4(interp_fl(0.5, 1.5, Kernel::Nearest, Wrap::Border, Wrap::Border), [0.0, 1.0, 2.0, 3.0]);
        near4(interp_fl(0.5, 0.5, Kernel::Nearest, Wrap::Border, Wrap::Border), [255.0, 254.0, 217.0, 216.0]);
    }
    #[test] fn bilinear_char_exact_samples() {
        assert_eq!(to_byte(interp_fl(1.0, 2.0, Kernel::Bilinear, Wrap::Border, Wrap::Border)), [73, 108, 153, 251]);
        assert_eq!(to_byte(interp_fl(2.0, 0.0, Kernel::Bilinear, Wrap::Border, Wrap::Border)), [240, 160, 90, 20]);
    }
    #[test] fn bilinear_char_halfway_u_samples() {
        assert_eq!(to_byte(interp_fl(0.5, 1.0, Kernel::Bilinear, Wrap::Border, Wrap::Border)), [31, 37, 42, 48]);
        assert_eq!(to_byte(interp_fl(0.5, 0.0, Kernel::Bilinear, Wrap::Border, Wrap::Border)), [243, 242, 224, 223]);
    }
    #[test] fn bilinear_char_halfway_v_samples() {
        assert_eq!(to_byte(interp_fl(0.0, 1.5, Kernel::Bilinear, Wrap::Border, Wrap::Border)), [1, 2, 3, 4]);
        assert_eq!(to_byte(interp_fl(2.0, 1.5, Kernel::Bilinear, Wrap::Border, Wrap::Border)), [127, 128, 129, 130]);
    }
    #[test] fn bilinear_char_samples() {
        assert_eq!(to_byte(interp_fl(1.25, 0.625, Kernel::Bilinear, Wrap::Border, Wrap::Border)), [136, 133, 132, 130]);
        assert_eq!(to_byte(interp_fl(1.4, 0.1, Kernel::Bilinear, Wrap::Border, Wrap::Border)), [219, 191, 167, 142]);
    }
    #[test] fn bilinear_float_samples() {
        near4(interp_fl(1.25, 0.625, Kernel::Bilinear, Wrap::Border, Wrap::Border), [135.9375, 133.28125, 131.5625, 129.84375]);
        near4(interp_fl(1.4, 0.1, Kernel::Bilinear, Wrap::Border, Wrap::Border), [219.36, 191.2, 166.64, 142.08]);
    }
    #[test] fn bilinear_char_partially_outside_image_border() {
        assert_eq!(to_byte(interp_fl(-0.5, 2.0, Kernel::Bilinear, Wrap::Border, Wrap::Border)), [1, 1, 2, 2]);
        assert_eq!(to_byte(interp_fl(1.25, 2.9, Kernel::Bilinear, Wrap::Border, Wrap::Border)), [9, 11, 15, 22]);
        assert_eq!(to_byte(interp_fl(2.2, -0.1, Kernel::Bilinear, Wrap::Border, Wrap::Border)), [173, 115, 65, 14]);
    }
    #[test] fn bilinear_char_partially_outside_image() {
        assert_eq!(to_byte(interp_fl(-0.5, 2.0, Kernel::Bilinear, Wrap::Extend, Wrap::Extend)), [1, 2, 3, 4]);
        assert_eq!(to_byte(interp_fl(1.25, 2.9, Kernel::Bilinear, Wrap::Extend, Wrap::Extend)), [87, 113, 147, 221]);
        assert_eq!(to_byte(interp_fl(2.2, -0.1, Kernel::Bilinear, Wrap::Extend, Wrap::Extend)), [240, 160, 90, 20]);
    }
    #[test] fn bilinear_char_partially_outside_image_wrap() {
        assert_eq!(to_byte(interp_fl(-0.5, 2.0, Kernel::Bilinear, Wrap::Repeat, Wrap::Repeat)), [65, 66, 67, 68]);
        assert_eq!(to_byte(interp_fl(1.25, 2.9, Kernel::Bilinear, Wrap::Repeat, Wrap::Repeat)), [218, 203, 190, 182]);
        assert_eq!(to_byte(interp_fl(2.2, -0.1, Kernel::Bilinear, Wrap::Repeat, Wrap::Repeat)), [229, 171, 114, 64]);
        let _ = to_byte(interp_fl(f32::INFINITY, f32::NEG_INFINITY, Kernel::Bilinear, Wrap::Repeat, Wrap::Repeat)); // no assertion upstream (must not assert/panic)
    }
    #[test] fn bilinear_float_partially_outside_image_border() {
        near4(interp_fl(-0.5, 2.0, Kernel::Bilinear, Wrap::Border, Wrap::Border), [0.5, 1.0, 1.5, 2.0]);
        near4(interp_fl(1.25, 2.9, Kernel::Bilinear, Wrap::Border, Wrap::Border), [8.675, 11.325, 14.725, 22.1]);
        near4(interp_fl(2.2, -0.1, Kernel::Bilinear, Wrap::Border, Wrap::Border), [172.8, 115.2, 64.8, 14.4]);
    }
    #[test] fn bilinear_float_partially_outside_image() {
        near4(interp_fl(-0.5, 2.0, Kernel::Bilinear, Wrap::Extend, Wrap::Extend), [1.0, 2.0, 3.0, 4.0]);
        near4(interp_fl(1.25, 2.9, Kernel::Bilinear, Wrap::Extend, Wrap::Extend), [86.75, 113.25, 147.25, 221.0]);
        near4(interp_fl(2.2, -0.1, Kernel::Bilinear, Wrap::Extend, Wrap::Extend), [240.0, 160.0, 90.0, 20.0]);
        near4(interp_fl(1e10, -1e10, Kernel::Bilinear, Wrap::Extend, Wrap::Extend), [240.0, 160.0, 90.0, 20.0]);
    }
    #[test] fn bilinear_float_partially_outside_image_wrap() {
        near4(interp_fl(-0.5, 2.0, Kernel::Bilinear, Wrap::Repeat, Wrap::Repeat), [64.5, 65.5, 66.5, 67.5]);
        near4(interp_fl(-0.5, 2.0, Kernel::Bilinear, Wrap::Repeat, Wrap::Repeat), [64.5, 65.5, 66.5, 67.5]);
        near4(interp_fl(1.25, 2.9, Kernel::Bilinear, Wrap::Repeat, Wrap::Repeat), [217.92502, 202.57501, 190.22501, 181.85]);
        near4(interp_fl(1.25, 2.9, Kernel::Bilinear, Wrap::Repeat, Wrap::Repeat), [217.92502, 202.57501, 190.22501, 181.85]);
        near4(interp_fl(2.2, -0.1, Kernel::Bilinear, Wrap::Repeat, Wrap::Repeat), [228.96, 171.27998, 114.32, 63.84]);
        near4(interp_fl(2.2, -0.1, Kernel::Bilinear, Wrap::Repeat, Wrap::Repeat), [228.96, 171.27998, 114.32, 63.84]);
        near4(interp_fl(-0.5, 2.75, Kernel::Bilinear, Wrap::Extend, Wrap::Repeat), [191.5, 191.0, 163.5, 163.0]);
        near4(interp_fl(-0.5, 5.75, Kernel::Bilinear, Wrap::Extend, Wrap::Repeat), [191.5, 191.0, 163.5, 163.0]);
    }
    #[test] fn bilinear_char_fully_outside_image() {
        assert_eq!(to_byte(interp_fl(-1.5, 0.0, Kernel::Bilinear, Wrap::Border, Wrap::Border)), [0, 0, 0, 0]);
        assert_eq!(to_byte(interp_fl(-1.1, 0.0, Kernel::Bilinear, Wrap::Border, Wrap::Border)), [0, 0, 0, 0]);
        assert_eq!(to_byte(interp_fl(3.0, 0.0, Kernel::Bilinear, Wrap::Border, Wrap::Border)), [0, 0, 0, 0]);
        assert_eq!(to_byte(interp_fl(5.0, 0.0, Kernel::Bilinear, Wrap::Border, Wrap::Border)), [0, 0, 0, 0]);
        assert_eq!(to_byte(interp_fl(0.0, -3.2, Kernel::Bilinear, Wrap::Border, Wrap::Border)), [0, 0, 0, 0]);
        assert_eq!(to_byte(interp_fl(0.0, -1.5, Kernel::Bilinear, Wrap::Border, Wrap::Border)), [0, 0, 0, 0]);
        assert_eq!(to_byte(interp_fl(0.0, 3.1, Kernel::Bilinear, Wrap::Border, Wrap::Border)), [0, 0, 0, 0]);
        assert_eq!(to_byte(interp_fl(0.0, 500.0, Kernel::Bilinear, Wrap::Border, Wrap::Border)), [0, 0, 0, 0]);
    }
    #[test] fn bilinear_float_fully_outside_image() {
        near4(interp_fl(-1.5, 0.0, Kernel::Bilinear, Wrap::Border, Wrap::Border), [0.0, 0.0, 0.0, 0.0]);
        near4(interp_fl(-1.1, 0.0, Kernel::Bilinear, Wrap::Border, Wrap::Border), [0.0, 0.0, 0.0, 0.0]);
        near4(interp_fl(3.0, 0.0, Kernel::Bilinear, Wrap::Border, Wrap::Border), [0.0, 0.0, 0.0, 0.0]);
        near4(interp_fl(5.0, 0.0, Kernel::Bilinear, Wrap::Border, Wrap::Border), [0.0, 0.0, 0.0, 0.0]);
        near4(interp_fl(0.0, -3.2, Kernel::Bilinear, Wrap::Border, Wrap::Border), [0.0, 0.0, 0.0, 0.0]);
        near4(interp_fl(0.0, -1.5, Kernel::Bilinear, Wrap::Border, Wrap::Border), [0.0, 0.0, 0.0, 0.0]);
        near4(interp_fl(0.0, 3.1, Kernel::Bilinear, Wrap::Border, Wrap::Border), [0.0, 0.0, 0.0, 0.0]);
        near4(interp_fl(0.0, 500.0, Kernel::Bilinear, Wrap::Border, Wrap::Border), [0.0, 0.0, 0.0, 0.0]);
    }
    #[test] fn cubic_b_spline_char_exact_samples() {
        assert_eq!(to_byte(interp_fl(1.0, 2.0, Kernel::CubicBSpline, Wrap::Extend, Wrap::Extend)), [69, 90, 116, 172]);
        assert_eq!(to_byte(interp_fl(2.0, 0.0, Kernel::CubicBSpline, Wrap::Extend, Wrap::Extend)), [218, 163, 115, 66]);
    }
    #[test] fn cubic_b_spline_char_samples() {
        assert_eq!(to_byte(interp_fl(1.25, 0.625, Kernel::CubicBSpline, Wrap::Extend, Wrap::Extend)), [142, 136, 131, 128]);
        assert_eq!(to_byte(interp_fl(1.4, 0.1, Kernel::CubicBSpline, Wrap::Extend, Wrap::Extend)), [202, 177, 154, 132]);
    }
    #[test] fn cubic_b_spline_float_samples() {
        near4(interp_fl(1.25, 0.625, Kernel::CubicBSpline, Wrap::Extend, Wrap::Extend), [142.14418, 136.255798, 130.87924, 127.85243]);
        near4(interp_fl(1.4, 0.1, Kernel::CubicBSpline, Wrap::Extend, Wrap::Extend), [202.36082, 177.13397, 154.21078, 132.30153]);
    }
    #[test] fn cubic_b_spline_char_partially_outside_image() {
        assert_eq!(to_byte(interp_fl(-0.5, 2.0, Kernel::CubicBSpline, Wrap::Extend, Wrap::Extend)), [2, 4, 6, 8]);
        assert_eq!(to_byte(interp_fl(1.25, 2.9, Kernel::CubicBSpline, Wrap::Extend, Wrap::Extend)), [85, 107, 135, 195]);
        assert_eq!(to_byte(interp_fl(2.2, -0.1, Kernel::CubicBSpline, Wrap::Extend, Wrap::Extend)), [225, 161, 105, 49]);
    }
    #[test] fn cubic_b_spline_float_partially_outside_image() {
        near4(interp_fl(-0.5, 2.0, Kernel::CubicBSpline, Wrap::Extend, Wrap::Extend), [2.29861, 3.92014, 5.71528, 8.430554]);
        near4(interp_fl(-0.5, 2.0, Kernel::CubicBSpline, Wrap::Extend, Wrap::Extend), [2.29861, 3.92014, 5.71528, 8.430554]);
        near4(interp_fl(1.25, 2.9, Kernel::CubicBSpline, Wrap::Extend, Wrap::Extend), [85.41022, 107.21497, 135.13849, 195.49146]);
        near4(interp_fl(1.25, 2.9, Kernel::CubicBSpline, Wrap::Extend, Wrap::Extend), [85.41022, 107.21497, 135.13849, 195.49146]);
        near4(interp_fl(2.2, -0.1, Kernel::CubicBSpline, Wrap::Extend, Wrap::Extend), [224.73579, 160.66783, 104.63521, 48.60260]);
        near4(interp_fl(2.2, -0.1, Kernel::CubicBSpline, Wrap::Extend, Wrap::Extend), [224.73579, 160.66783, 104.63521, 48.60260]);
        near4(interp_fl(2.2, -0.1, Kernel::CubicBSpline, Wrap::Border, Wrap::Border), [122.66441, 89.68848, 60.85706, 32.02566]);
        near4(interp_fl(2.2, -0.1, Kernel::CubicBSpline, Wrap::Repeat, Wrap::Repeat), [189.57422, 157.32167, 122.71796, 95.81750]);
    }
    #[test] fn cubic_mitchell_char_exact_samples() {
        assert_eq!(to_byte(interp_fl(1.0, 2.0, Kernel::CubicMitchell, Wrap::Extend, Wrap::Extend)), [72, 101, 140, 223]);
        assert_eq!(to_byte(interp_fl(2.0, 0.0, Kernel::CubicMitchell, Wrap::Extend, Wrap::Extend)), [233, 162, 99, 37]);
    }
    #[test] fn cubic_mitchell_char_samples() {
        assert_eq!(to_byte(interp_fl(1.25, 0.625, Kernel::CubicMitchell, Wrap::Extend, Wrap::Extend)), [135, 132, 130, 127]);
        assert_eq!(to_byte(interp_fl(1.4, 0.1, Kernel::CubicMitchell, Wrap::Extend, Wrap::Extend)), [216, 189, 167, 143]);
    }
    #[test] fn cubic_mitchell_float_samples() {
        near4(interp_fl(1.25, 0.625, Kernel::CubicMitchell, Wrap::Extend, Wrap::Extend), [134.5659, 131.91309, 130.17685, 126.66989]);
        near4(interp_fl(1.4, 0.1, Kernel::CubicMitchell, Wrap::Extend, Wrap::Extend), [216.27115, 189.30673, 166.93599, 143.31964]);
    }
    #[test] fn cubic_mitchell_char_partially_outside_image() {
        assert_eq!(to_byte(interp_fl(-0.5, 2.0, Kernel::CubicMitchell, Wrap::Extend, Wrap::Extend)), [0, 0, 0, 0]);
        assert_eq!(to_byte(interp_fl(1.25, 2.9, Kernel::CubicMitchell, Wrap::Extend, Wrap::Extend)), [88, 116, 151, 228]);
        assert_eq!(to_byte(interp_fl(2.2, -0.1, Kernel::CubicMitchell, Wrap::Extend, Wrap::Extend)), [239, 159, 89, 19]);
    }
    #[test] fn cubic_mitchell_float_partially_outside_image() {
        near4(interp_fl(-0.5, 2.0, Kernel::CubicMitchell, Wrap::Extend, Wrap::Extend), [0.0, 0.0, 0.0, 0.0]);
        near4(interp_fl(1.25, 2.9, Kernel::CubicMitchell, Wrap::Extend, Wrap::Extend), [87.98676, 115.63634, 151.13014, 228.19823]);
        near4(interp_fl(2.2, -0.1, Kernel::CubicMitchell, Wrap::Extend, Wrap::Extend), [238.6136, 158.58293, 88.55761, 18.53225]);
    }
}
