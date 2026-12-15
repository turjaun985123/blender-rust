//! Rust equivalent of upstream `source/blender/editors/uvedit/uvedit_draw.cc`.
//! Cursor geometry computed as data; GPU submission is the caller's job.

pub const ORIGINAL_PATH: &str = "source/blender/editors/uvedit/uvedit_draw.cc";
pub const ORIGINAL_LINES: u32 = 97;
pub const STATUS: &str = "written-partial: GPU immediate-mode submission replaced by computed line-segment data";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineSegment { pub a: [f32; 2], pub b: [f32; 2] }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CursorDraw {
    pub diamond: [LineSegment; 4],
    pub cross: [LineSegment; 4],
    pub diamond_color: [f32; 4], pub diamond_color2: [f32; 4],
    pub cross_color: [f32; 4], pub cross_color2: [f32; 4],
    pub diamond_dash_width: f32, pub cross_dash_width: f32,
    pub udash_factor: f32, pub line_width: f32,
}
/// `pixel_size` is View2D pixel size; scale mirrors 256 * UI_SCALE_FAC.
pub fn ed_image_draw_cursor(cursor: [f32; 2], pixel_size: [f32; 2], ui_scale: f32)
    -> CursorDraw {
    let x = pixel_size[0] * 256.0 * ui_scale;
    let y = pixel_size[1] * 256.0 * ui_scale;
    let seg = |a: [f32; 2], b: [f32; 2]| LineSegment {
        a: [cursor[0] + a[0], cursor[1] + a[1]],
        b: [cursor[0] + b[0], cursor[1] + b[1]],
    };
    CursorDraw {
        diamond: [
            seg([-0.05 * x, 0.0], [0.0, 0.05 * y]),
            seg([0.0, 0.05 * y], [0.05 * x, 0.0]),
            seg([0.05 * x, 0.0], [0.0, -0.05 * y]),
            seg([0.0, -0.05 * y], [-0.05 * x, 0.0]),
        ],
        cross: [
            seg([-0.020 * x, 0.0], [-0.1 * x, 0.0]),
            seg([0.1 * x, 0.0], [0.020 * x, 0.0]),
            seg([0.0, -0.020 * y], [0.0, -0.1 * y]),
            seg([0.0, 0.1 * y], [0.0, 0.020 * y]),
        ],
        diamond_color: [1.0, 0.0, 0.0, 1.0],
        diamond_color2: [1.0, 1.0, 1.0, 1.0],
        cross_color: [1.0, 1.0, 1.0, 1.0],
        cross_color2: [0.0, 0.0, 0.0, 1.0],
        diamond_dash_width: 8.0, cross_dash_width: 2.0,
        udash_factor: 0.5, line_width: 1.0,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn geometry() {
        let d = ed_image_draw_cursor([0.5, 0.5], [0.001, 0.001], 1.0);
        // 0.05 * 256 * 0.001 = 0.0128
        assert!((d.diamond[0].a[0] - (0.5 - 0.0128)).abs() < 1e-6);
        assert_eq!(d.diamond[0].b, d.diamond[1].a);
        assert_eq!(d.cross[0].a[1], 0.5);
        assert_eq!(d.diamond_dash_width, 8.0);
    }
}
