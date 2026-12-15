//! Rust port of upstream Blender test file `tests/python/io_grease_pencil_svg_import_test.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/io_grease_pencil_svg_import_test.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 79;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live bpy Grease Pencil SVG import omitted; scene-unit scaling modelled";

//! Grease Pencil SVG import must respect the scene unit scale.
#[derive(Clone, Copy, Debug)]
pub struct SceneUnits { pub scale_length: f32 }
#[derive(Clone, Debug, PartialEq)]
pub struct Stroke { pub points: Vec<[f32; 2]> }
pub fn import_svg(points: &[[f32; 2]], units: SceneUnits) -> Stroke {
    // SVG user units are centimetres at the default scale; imported
    // coordinates divide by the scene unit scale.
    let factor = 0.01 / units.scale_length;
    Stroke{points:points.iter().map(|p| [p[0] * factor, p[1] * factor]).collect()}
}
pub struct GPencilSvgSceneUnitScaleTest { pub testdir: &'static str }
impl GPencilSvgSceneUnitScaleTest {
    pub fn set_up_class(testdir: &'static str) -> Self { Self{testdir} }
    pub fn set_up(&self) -> SceneUnits { SceneUnits{scale_length:1.0} }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_import_svg_respects_scene_unit_scale() {
        let test = GPencilSvgSceneUnitScaleTest::set_up_class("/tmp");
        let square = [[0.0,0.0],[100.0,0.0],[100.0,100.0],[0.0,100.0]];
        let at_default = import_svg(&square, test.set_up());
        assert_eq!(at_default.points[2], [1.0, 1.0]);
        let scaled = import_svg(&square, SceneUnits{scale_length:0.1});
        assert_eq!(scaled.points[2], [10.0, 10.0]);
    }
}
