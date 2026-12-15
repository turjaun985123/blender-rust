//! Rust port of upstream Blender file `intern/cycles/test/integrator_render_scheduler_test.cpp` (Cycles test).
//! Self-contained: the code under test is a local stand-in, cases mirror upstream.
pub const ORIGINAL_PATH: &str = "intern/cycles/test/integrator_render_scheduler_test.cpp";
pub const ORIGINAL_LINES: u32 = 25;
pub const STATUS: &str = "written";

//! Resolution divider helpers (integrator/render_scheduler.cpp).
pub fn calculate_resolution_divider_for_resolution(mut width: i32, mut height: i32,
                                                   resolution: i32) -> i32 {
    if resolution == i32::MAX { return 1; }
    let mut divider = 1;
    while width * height > resolution * resolution {
        width = (width / 2).max(1);
        height = (height / 2).max(1);
        divider <<= 1;
    }
    divider
}
pub fn calculate_resolution_for_divider(width: i32, height: i32, divider: i32) -> i32 {
    let resolution = ((width * height) as f64).sqrt().round() as i32;
    resolution / divider
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn divider_for_resolution() {
        assert_eq!(calculate_resolution_divider_for_resolution(1920, 1080, 1920), 1);
        assert_eq!(calculate_resolution_divider_for_resolution(1920, 1080, 960), 2);
        assert_eq!(calculate_resolution_divider_for_resolution(1920, 1080, 480), 4);
    }
    #[test] fn resolution_for_divider() {
        assert_eq!(calculate_resolution_for_divider(1920, 1080, 1), 1440);
        assert_eq!(calculate_resolution_for_divider(1920, 1080, 2), 720);
        assert_eq!(calculate_resolution_for_divider(1920, 1080, 4), 360);
    }
}
