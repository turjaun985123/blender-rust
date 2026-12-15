//! Detail-size conversion tests: constant detail must round-trip through
//! brush-percent and relative detail back to the same detail size.
//! The conversion formulas are reproduced locally (identity object matrix,
//! so object scale is 1) exactly as in the dyntopo detail-size helpers.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_detail_test.cc";
pub const ORIGINAL_LINES: u32 = 56;
pub const STATUS: &str = "written";

pub const CONSTANT_DETAIL: f32 = 50.0;
pub const BRUSH_RADIUS: f32 = 0.5;
pub const PIXEL_RADIUS: f32 = 200.0;
pub const PIXEL_SIZE: f32 = 100.0;
/// Upstream relative-detail scale factor.
pub const RELATIVE_SCALE_FACTOR: f32 = 0.4;

/// Identity object_to_world matrix stand-in: scale is exactly 1.
pub fn identity_object_scale() -> f32 { 1.0 }

pub fn constant_to_detail_size(constant_detail: f32, object_scale: f32) -> f32 {
    1.0 / (constant_detail * object_scale)
}
pub fn brush_to_detail_size(brush_percent: f32, brush_radius: f32) -> f32 {
    brush_radius * brush_percent / 100.0
}
pub fn relative_to_detail_size(relative_detail: f32, brush_radius: f32,
                               pixel_radius: f32, pixel_size: f32) -> f32 {
    (brush_radius / pixel_radius) * (relative_detail * pixel_size) / RELATIVE_SCALE_FACTOR
}
pub fn constant_to_brush_detail(constant_detail: f32, brush_radius: f32,
                                object_scale: f32) -> f32 {
    100.0 / (constant_detail * brush_radius * object_scale)
}
pub fn constant_to_relative_detail(constant_detail: f32, brush_radius: f32,
    pixel_radius: f32, pixel_size: f32, object_scale: f32) -> f32 {
    (pixel_radius / brush_radius) * (RELATIVE_SCALE_FACTOR / pixel_size)
        * (1.0 / (constant_detail * object_scale))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn assert_float_eq(expected: f32, actual: f32) {
        assert!((expected - actual).abs() <= f32::EPSILON * expected.abs().max(1.0),
                "expected {expected}, got {actual}");
    }
    #[test]
    fn constant_to_brush_detail_round_trip() {
        let scale = identity_object_scale();
        let brush_percent = constant_to_brush_detail(CONSTANT_DETAIL, BRUSH_RADIUS, scale);
        let converted = brush_to_detail_size(brush_percent, BRUSH_RADIUS);
        let expected = constant_to_detail_size(CONSTANT_DETAIL, scale);
        assert_float_eq(expected, converted);
    }
    #[test]
    fn constant_to_relative_detail_round_trip() {
        let scale = identity_object_scale();
        let relative_detail = constant_to_relative_detail(
            CONSTANT_DETAIL, BRUSH_RADIUS, PIXEL_RADIUS, PIXEL_SIZE, scale);
        let converted = relative_to_detail_size(
            relative_detail, BRUSH_RADIUS, PIXEL_RADIUS, PIXEL_SIZE);
        let expected = constant_to_detail_size(CONSTANT_DETAIL, scale);
        assert_float_eq(expected, converted);
    }
}
