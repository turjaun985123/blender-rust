//! GridHelpers.cpp: default view proscenium (buffer/border zones).
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/geometry/GridHelpers.cpp";
pub const ORIGINAL_LINES: u32 = 35;
pub const STATUS: &str = "written";
pub const BUFFER_ZONE: f64 = 0.05;
pub const BORDER_ZONE: f64 = 0.0;
/// viewport = [x, y, width, height]; only width/height are used upstream.
pub fn get_default_view_proscenium(viewport: [i32; 4]) -> [f64; 4] {
    [viewport[2] as f64 * (BORDER_ZONE - BUFFER_ZONE),
     viewport[2] as f64 * (1.0 - BORDER_ZONE + BUFFER_ZONE),
     viewport[3] as f64 * (BORDER_ZONE - BUFFER_ZONE),
     viewport[3] as f64 * (1.0 - BORDER_ZONE + BUFFER_ZONE)] }
/// Transform destructor is defaulted upstream; marker for the descriptor.
pub const TRANSFORM_DESTRUCTOR_DEFAULTED: bool = true;
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { assert_eq!(get_default_view_proscenium([0, 0, 100, 200]),
        [-5.0, 105.0, -10.0, 210.0]);
        assert_eq!(BUFFER_ZONE, 0.05); assert_eq!(BORDER_ZONE, 0.0); } }
