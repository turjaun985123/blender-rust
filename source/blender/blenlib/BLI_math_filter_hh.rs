//! Rust conversion of upstream Blender file
//! `source/blender/blenlib/BLI_math_filter.hh` (upstream commit
//! 7d892b4e): the `blender::math::FilterKernel` enum and
//! `filter_kernel_value` declaration.
//!
//! Upstream the header only declares the function (definition in
//! `intern/math_filter.cc`); the body below follows that definition,
//! including its fixed `1.6` kernel scale, so this unit is usable
//! standalone. All kernels are even functions of `x`; `x` is documented
//! upstream as ranging from -1 to 1, and values outside a kernel's
//! support return `0.0` (the Gaussian tails off instead).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_math_filter.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 28;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Reconstruction filter kernels (`blender::math::FilterKernel`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FilterKernel {
    Box,
    Tent,
    Quad,
    Cubic,
    Catrom,
    Gauss,
    /// Mitchell & Netravali's two-parameter cubic.
    Mitch,
}

/// Quadratic B-spline kernel, support `|x| < 1.5`.
fn filt_quadratic(x: f32) -> f32 {
    let x = x.abs();
    if x < 0.5 {
        0.75 - x * x
    } else if x < 1.5 {
        0.5 * (x - 1.5) * (x - 1.5)
    } else {
        0.0
    }
}

/// Cubic B-spline kernel, support `|x| < 2`.
fn filt_cubic(x: f32) -> f32 {
    let x = x.abs();
    let x2 = x * x;
    if x < 1.0 {
        0.5 * x * x2 - x2 + 2.0 / 3.0
    } else if x < 2.0 {
        let t = 2.0 - x;
        t * t * t / 6.0
    } else {
        0.0
    }
}

/// Catmull-Rom spline kernel, support `|x| < 2`.
fn filt_catrom(x: f32) -> f32 {
    let x = x.abs();
    let x2 = x * x;
    if x < 1.0 {
        1.5 * x2 * x - 2.5 * x2 + 1.0
    } else if x < 2.0 {
        -0.5 * x2 * x + 2.5 * x2 - 4.0 * x + 2.0
    } else {
        0.0
    }
}

/// Mitchell-Netravali kernel with `B = C = 1/3`, support `|x| < 2`.
fn filt_mitchell(x: f32) -> f32 {
    let (b, c) = (1.0 / 3.0, 1.0 / 3.0);
    let p0 = (6.0 - 2.0 * b) / 6.0;
    let p2 = (-18.0 + 12.0 * b + 6.0 * c) / 6.0;
    let p3 = (12.0 - 9.0 * b - 6.0 * c) / 6.0;
    let q0 = (8.0 * b + 24.0 * c) / 6.0;
    let q1 = (-12.0 * b - 48.0 * c) / 6.0;
    let q2 = (6.0 * b + 30.0 * c) / 6.0;
    let q3 = (-b - 6.0 * c) / 6.0;
    if !(-2.0..2.0).contains(&x) {
        0.0
    } else if x < -1.0 {
        q0 - x * (q1 - x * (q2 - x * q3))
    } else if x < 0.0 {
        p0 + x * x * (p2 - x * p3)
    } else if x < 1.0 {
        p0 + x * x * (p2 + x * p3)
    } else {
        q0 + x * (q1 + x * (q2 + x * q3))
    }
}

/// `blender::math::filter_kernel_value`: value of `kernel` at `x`,
/// where `x` ranges from -1 to 1. The smooth kernels are evaluated at
/// `1.6 * |x|` (the upstream fixed scale), which keeps their support
/// inside that range.
pub fn filter_kernel_value(kernel: FilterKernel, x: f32) -> f32 {
    const SCALE: f32 = 1.6;
    let x = x.abs();
    match kernel {
        FilterKernel::Box => {
            if x > 1.0 {
                0.0
            } else {
                1.0
            }
        }
        FilterKernel::Tent => {
            if x > 1.0 {
                0.0
            } else {
                1.0 - x
            }
        }
        FilterKernel::Quad => filt_quadratic(x * SCALE),
        FilterKernel::Cubic => filt_cubic(x * SCALE),
        FilterKernel::Catrom => filt_catrom(x * SCALE),
        FilterKernel::Gauss => {
            let two_scale2 = 2.0 * SCALE * SCALE;
            let x = x * 3.0 * SCALE;
            1.0 / (core::f32::consts::PI * two_scale2).sqrt() * (-x * x / two_scale2).exp()
        }
        FilterKernel::Mitch => filt_mitchell(x * SCALE),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-6
    }

    #[test]
    fn box_and_tent() {
        assert_eq!(filter_kernel_value(FilterKernel::Box, 0.0), 1.0);
        assert_eq!(filter_kernel_value(FilterKernel::Box, 1.0), 1.0);
        assert_eq!(filter_kernel_value(FilterKernel::Box, 1.5), 0.0);
        assert_eq!(filter_kernel_value(FilterKernel::Tent, 0.0), 1.0);
        assert_eq!(filter_kernel_value(FilterKernel::Tent, 0.25), 0.75);
        assert_eq!(filter_kernel_value(FilterKernel::Tent, -1.0), 0.0);
        assert_eq!(filter_kernel_value(FilterKernel::Tent, 2.0), 0.0);
    }

    #[test]
    fn spline_centers() {
        assert!(close(filter_kernel_value(FilterKernel::Quad, 0.0), 0.75));
        assert!(close(
            filter_kernel_value(FilterKernel::Cubic, 0.0),
            2.0 / 3.0
        ));
        assert!(close(filter_kernel_value(FilterKernel::Catrom, 0.0), 1.0));
        // Mitchell B=C=1/3 center: (6 - 2/3) / 6 = 8/9.
        assert!(close(
            filter_kernel_value(FilterKernel::Mitch, 0.0),
            8.0 / 9.0
        ));
        // Gaussian center: 1 / sqrt(pi * 2 * 1.6^2).
        assert!(close(
            filter_kernel_value(FilterKernel::Gauss, 0.0),
            0.249_338_9
        ));
    }

    #[test]
    fn symmetry_and_support() {
        for kernel in [
            FilterKernel::Box,
            FilterKernel::Tent,
            FilterKernel::Quad,
            FilterKernel::Cubic,
            FilterKernel::Catrom,
            FilterKernel::Gauss,
            FilterKernel::Mitch,
        ] {
            assert_eq!(
                filter_kernel_value(kernel, 0.3),
                filter_kernel_value(kernel, -0.3)
            );
        }
        // Scaled support ends before |x| = 1 for the splines
        // (1.5/1.6 for Quad, 2/1.6 > 1 for the cubics, so check Quad
        // at 1 and the cubics beyond their scaled support).
        assert_eq!(filter_kernel_value(FilterKernel::Quad, 1.0), 0.0);
        assert_eq!(filter_kernel_value(FilterKernel::Cubic, 1.3), 0.0);
        assert_eq!(filter_kernel_value(FilterKernel::Catrom, 1.3), 0.0);
        assert_eq!(filter_kernel_value(FilterKernel::Mitch, 1.3), 0.0);
        // Gaussian has no finite support but decays.
        assert!(filter_kernel_value(FilterKernel::Gauss, 1.0) > 0.0);
        assert!(
            filter_kernel_value(FilterKernel::Gauss, 1.0)
                < filter_kernel_value(FilterKernel::Gauss, 0.0)
        );
    }
}
