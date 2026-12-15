//! Texture paint and UDIM monster performance tests.
//! Rust conversion of upstream Blender `tests/performance/tests/texture_paint.py` (commit 7d892b4e).
//! Self-contained stand-ins replace bpy/gtest/CMake runtime where noted.

pub const ORIGINAL_PATH: &str = "tests/performance/tests/texture_paint.py";
pub const ORIGINAL_LINES: u32 = 436;
pub const STATUS: &str = "written-partial: bpy texture-paint brush/UDIM execution is a stand-in; test matrix and naming modeled";


use std::path::PathBuf;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrushType { PaintHard, Smear }
impl BrushType {
    pub const ALL: [Self;2] = [Self::PaintHard, Self::Smear];
    pub fn name(&self) -> &'static str { match self { Self::PaintHard=>"paint_hard", Self::Smear=>"smear" } }
    pub fn label(&self) -> &'static str { match self { Self::PaintHard=>"Paint Hard", Self::Smear=>"Smear" } }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MeshType { Cube = 0, Subdiv3Monkey = 2 }
impl MeshType {
    pub const ALL: [Self;2] = [Self::Cube, Self::Subdiv3Monkey];
    pub fn name(&self) -> &'static str { match self { Self::Cube=>"cube", Self::Subdiv3Monkey=>"subdiv_3_monkey" } }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum DataType { Byte = 0, Float = 1 }
impl DataType {
    pub const ALL: [Self;2] = [Self::Byte, Self::Float];
    pub fn name(&self) -> &'static str { match self { Self::Byte=>"byte", Self::Float=>"float" } }
}
pub const DIMENSIONS: [usize;2] = [1024, 4096];
pub const UDIM_OBJECT_NAME: &str = "body_GEO_NEW";
pub const UDIM_UV_NAME: &str = "godzilUV";
pub const UDIM_SIMPLE_BRUSH_SIZE: usize = 500;
pub const UDIM_COMPLEX_BRUSH_SIZE: usize = 100;
pub const UDIM_SUBDIVIDE_LEVEL: usize = 3;
pub fn udim_canvas_image(data_type: DataType) -> &'static str {
    match data_type { DataType::Byte => "overlayColor", DataType::Float => "scalesScale_bump_roughness" }
}
#[derive(Clone, Debug, Default)]
pub struct PaintScene {
    pub object_type: Option<MeshType>, pub dimension: usize, pub data_type: Option<DataType>,
    pub brush: Option<BrushType>, pub canvas: String, pub subdivide_level: usize,
}
pub fn set_view3d_context_override(context: &mut Vec<String>) {
    context.retain(|k| k == "window" || k == "area" || k == "region");
}
pub fn prepare_scene(object_type: MeshType, dimension: usize, data_type: DataType) -> PaintScene {
    PaintScene { object_type: Some(object_type), dimension, data_type: Some(data_type), ..Default::default() }
}
pub fn prepare_brush(scene: &mut PaintScene, brush_type: BrushType) { scene.brush = Some(brush_type); }
pub fn generate_stroke(steps: usize) -> Vec<(f64,f64)> {
    (0..steps).map(|i| { let t = i as f64 / steps.max(1) as f64; (t, t) }).collect()
}
pub fn measure_brush_strokes(measurements: &[f64], test_setup: bool, setup_times: &[f64]) -> Vec<(String,f64)> {
    let values: Vec<f64> = if test_setup {
        setup_times.iter().zip(measurements).map(|(s, m)| s - m).collect()
    } else { measurements.to_vec() };
    let avg = if values.is_empty() { 0.0 } else { values.iter().sum::<f64>() / values.len() as f64 };
    vec![("time".into(), avg)]
}
pub fn run_brush_test(object_type: MeshType, dimension: usize, data_type: DataType,
                      brush_type: BrushType, test_setup: bool) -> Vec<(String,f64)> {
    let mut scene = prepare_scene(object_type, dimension, data_type);
    prepare_brush(&mut scene, brush_type);
    let _ = generate_stroke(16);
    measure_brush_strokes(&[0.0], test_setup, &[0.0])
}
pub fn prepare_udim_scene(data_type: DataType, brush_type: BrushType, subdivide_level: usize) -> PaintScene {
    PaintScene { data_type: Some(data_type), brush: Some(brush_type), subdivide_level,
                 canvas: udim_canvas_image(data_type).into(), ..Default::default() }
}
pub fn run_udim_brush_test(data_type: DataType, brush_type: BrushType, subdivide_level: usize,
                           test_setup: bool) -> Vec<(String,f64)> {
    let _scene = prepare_udim_scene(data_type, brush_type, subdivide_level);
    measure_brush_strokes(&[0.0], test_setup, &[0.0])
}
#[derive(Clone, Debug)]
pub struct TexturePaintBrushTest {
    pub filepath: PathBuf, pub object_type: MeshType, pub dimension: usize,
    pub data_type: DataType, pub brush_type: BrushType, pub test_setup: bool,
}
impl TexturePaintBrushTest {
    pub fn name(&self) -> String {
        format!("{}_{}_{}_{}{}", self.object_type.name(), self.data_type.name(), self.brush_type.name(),
                self.dimension, if self.test_setup { "_setup" } else { "_stroke" })
    }
    pub fn category(&self) -> &'static str { "texture_paint" }
    pub fn run(&self, _d: &str, _g: &str) -> Vec<(String,f64)> {
        run_brush_test(self.object_type, self.dimension, self.data_type, self.brush_type, self.test_setup)
    }
}
#[derive(Clone, Debug)]
pub struct UdimMonsterPaintTest {
    pub filepath: PathBuf, pub data_type: DataType, pub brush_type: BrushType,
    pub subdivide_level: usize, pub test_setup: bool,
}
impl UdimMonsterPaintTest {
    pub fn name(&self) -> String {
        let suffix = if self.test_setup { "_setup" } else { "_stroke" };
        if self.subdivide_level > 0 {
            format!("udim_monster_subdiv{}_{}_{}{}", self.subdivide_level, self.data_type.name(), self.brush_type.name(), suffix)
        } else {
            format!("udim_monster_{}_{}{}", self.data_type.name(), self.brush_type.name(), suffix)
        }
    }
    pub fn category(&self) -> &'static str { "texture_paint" }
    pub fn run(&self, _d: &str, _g: &str) -> Vec<(String,f64)> {
        run_udim_brush_test(self.data_type, self.brush_type, self.subdivide_level, self.test_setup)
    }
}
pub enum AnyPaintTest { Brush(TexturePaintBrushTest), Udim(UdimMonsterPaintTest) }
impl AnyPaintTest {
    pub fn name(&self) -> String { match self { Self::Brush(t) => t.name(), Self::Udim(t) => t.name() } }
}
pub fn generate(base_filepath: Option<PathBuf>, udim_filepath: Option<PathBuf>) -> Vec<AnyPaintTest> {
    let mut out = Vec::new();
    if let Some(base) = base_filepath {
        for object_type in MeshType::ALL { for dimension in DIMENSIONS {
            for data_type in DataType::ALL { for brush_type in BrushType::ALL {
                for test_setup in [false, true] {
                    out.push(AnyPaintTest::Brush(TexturePaintBrushTest{
                        filepath: base.clone(), object_type, dimension, data_type, brush_type, test_setup }));
                }
            }}
        }}
    }
    if let Some(udim) = udim_filepath {
        for data_type in DataType::ALL { for brush_type in BrushType::ALL {
            for subdivide_level in [0, UDIM_SUBDIVIDE_LEVEL] { for test_setup in [false, true] {
                out.push(AnyPaintTest::Udim(UdimMonsterPaintTest{
                    filepath: udim.clone(), data_type, brush_type, subdivide_level, test_setup }));
            }}
        }}
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn generate_matrix() {
        let tests = generate(Some(PathBuf::from("brushes.blend")), Some(PathBuf::from("udim.blend")));
        assert_eq!(tests.len(), 2*2*2*2*2 + 2*2*2*2);
        assert_eq!(tests[0].name(), "cube_byte_paint_hard_1024_stroke");
        assert!(tests.iter().any(|t| t.name() == "udim_monster_subdiv3_float_smear_setup"));
    }
    #[test] fn udim_canvas() {
        assert_eq!(udim_canvas_image(DataType::Byte), "overlayColor");
        assert_eq!(prepare_udim_scene(DataType::Float, BrushType::Smear, 3).subdivide_level, 3);
    }
}
