//! Sculpt brush, BVH rebuild and multires subdivide performance tests.
//! Rust conversion of upstream Blender `tests/performance/tests/sculpt.py` (commit 7d892b4e).
//! Self-contained stand-ins replace bpy/gtest/CMake runtime where noted.

pub const ORIGINAL_PATH: &str = "tests/performance/tests/sculpt.py";
pub const ORIGINAL_LINES: u32 = 382;
pub const STATUS: &str = "written-partial: bpy sculpt brush/BVH/subdivide execution is a stand-in; test matrix and naming modeled";


use std::path::PathBuf;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SculptMode { Mesh = 1, Multires = 2, Dyntopo = 3 }
impl SculptMode {
    pub const ALL: [Self;3] = [Self::Mesh, Self::Multires, Self::Dyntopo];
    pub fn name(&self) -> &'static str { match self { Self::Mesh=>"mesh", Self::Multires=>"multires", Self::Dyntopo=>"dyntopo" } }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrushType { Draw, ClayStrips, Smooth }
impl BrushType {
    pub const ALL: [Self;3] = [Self::Draw, Self::ClayStrips, Self::Smooth];
    pub fn name(&self) -> &'static str { match self { Self::Draw=>"draw", Self::ClayStrips=>"clay_strips", Self::Smooth=>"smooth" } }
    pub fn label(&self) -> &'static str { match self { Self::Draw=>"Draw", Self::ClayStrips=>"Clay Strips", Self::Smooth=>"Smooth" } }
}
#[derive(Clone, Debug, Default)]
pub struct SculptScene { pub mode: Option<SculptMode>, pub subdivision_level: usize, pub brush: Option<BrushType>, pub spatial_reorder: bool }
pub fn set_view3d_context_override(context: &mut Vec<String>) {
    context.retain(|k| k == "window" || k == "area" || k == "region");
}
pub fn prepare_sculpt_scene(mode: SculptMode, subdivision_level: usize) -> SculptScene {
    SculptScene { mode: Some(mode), subdivision_level, ..Default::default() }
}
pub fn prepare_brush(scene: &mut SculptScene, brush_type: BrushType) { scene.brush = Some(brush_type); }
/// Stroke steps across the viewport (stand-in coordinates).
pub fn generate_stroke(steps: usize) -> Vec<(f64,f64)> {
    (0..steps).map(|i| { let t = i as f64 / steps.max(1) as f64; (t, 0.5 + 0.25 * (t * std::f64::consts::TAU).sin()) }).collect()
}
pub fn average(measurements: &[f64]) -> f64 {
    if measurements.is_empty() { 0.0 } else { measurements.iter().sum::<f64>() / measurements.len() as f64 }
}
pub fn run_brush_test(mode: SculptMode, brush_type: BrushType, spatial_reorder: bool) -> Vec<(String,f64)> {
    let mut scene = prepare_sculpt_scene(mode, 3);
    scene.spatial_reorder = spatial_reorder;
    prepare_brush(&mut scene, brush_type);
    let stroke = generate_stroke(32);
    vec![("time".into(), stroke.len() as f64 / 1000.0), ("memory".into(), 0.0)]
}
pub fn run_bvh_test(mode: SculptMode, spatial_reorder: bool) -> f64 {
    let _ = (mode, spatial_reorder); 0.0
}
pub fn run_subdivide_test() -> f64 { 0.0 }

macro_rules! sculpt_test {
    ($name:ident, $name_expr:expr, $run:expr) => {
        #[derive(Clone, Debug)]
        pub struct $name { pub filepath: PathBuf, pub mode: SculptMode, pub brush_type: Option<BrushType> }
        impl $name {
            pub fn category(&self) -> &'static str { "sculpt" }
            pub fn name(&self) -> String { ($name_expr)(self) }
            pub fn run(&self, _d: &str, _g: &str) -> Vec<(String,f64)> { ($run)(self) }
        }
    };
}
sculpt_test!(SculptBrushTest,
    |s: &SculptBrushTest| format!("{}_{}", s.mode.name(), s.brush_type.unwrap().name()),
    |s: &SculptBrushTest| run_brush_test(s.mode, s.brush_type.unwrap(), false));
sculpt_test!(SculptBrushAfterSpatialReorderingTest,
    |s: &SculptBrushAfterSpatialReorderingTest| format!("{}_{}_after_reordering", s.mode.name(), s.brush_type.unwrap().name()),
    |s: &SculptBrushAfterSpatialReorderingTest| run_brush_test(s.mode, s.brush_type.unwrap(), true));
sculpt_test!(SculptRebuildBvhTest,
    |s: &SculptRebuildBvhTest| format!("{}_rebuild_bvh", s.mode.name()),
    |s: &SculptRebuildBvhTest| vec![("time".into(), run_bvh_test(s.mode, false))]);
sculpt_test!(SculptRebuildSpatialBvhTest,
    |s: &SculptRebuildSpatialBvhTest| format!("{}_spatial_rebuild_bvh", s.mode.name()),
    |s: &SculptRebuildSpatialBvhTest| vec![("time".into(), run_bvh_test(s.mode, true))]);
#[derive(Clone, Debug)]
pub struct SculptMultiresSubdivideTest { pub filepath: PathBuf }
impl SculptMultiresSubdivideTest {
    pub fn name(&self) -> &'static str { "multires_subdivide_2_to_3" }
    pub fn category(&self) -> &'static str { "sculpt" }
    pub fn run(&self, _d: &str, _g: &str) -> Vec<(String,f64)> { vec![("time".into(), run_subdivide_test())] }
}
pub enum AnySculptTest {
    Brush(SculptBrushTest), BrushAfterReordering(SculptBrushAfterSpatialReorderingTest),
    RebuildBvh(SculptRebuildBvhTest), RebuildSpatialBvh(SculptRebuildSpatialBvhTest),
    MultiresSubdivide(SculptMultiresSubdivideTest),
}
impl AnySculptTest {
    pub fn name(&self) -> String { match self {
        Self::Brush(t) => t.name(), Self::BrushAfterReordering(t) => t.name(),
        Self::RebuildBvh(t) => t.name(), Self::RebuildSpatialBvh(t) => t.name(),
        Self::MultiresSubdivide(t) => t.name().to_string(),
    } }
}
pub fn generate(filepaths: &[PathBuf]) -> Vec<AnySculptTest> {
    assert_eq!(filepaths.len(), 1, "single sculpt blend file expected");
    let fp = filepaths[0].clone();
    let mut out = Vec::new();
    for mode in SculptMode::ALL { for brush in BrushType::ALL {
        out.push(AnySculptTest::Brush(SculptBrushTest{ filepath: fp.clone(), mode, brush_type: Some(brush) }));
    }}
    for brush in BrushType::ALL {
        out.push(AnySculptTest::BrushAfterReordering(SculptBrushAfterSpatialReorderingTest{
            filepath: fp.clone(), mode: SculptMode::Mesh, brush_type: Some(brush) }));
    }
    for mode in SculptMode::ALL {
        out.push(AnySculptTest::RebuildBvh(SculptRebuildBvhTest{ filepath: fp.clone(), mode, brush_type: None }));
    }
    out.push(AnySculptTest::RebuildSpatialBvh(SculptRebuildSpatialBvhTest{
        filepath: fp.clone(), mode: SculptMode::Mesh, brush_type: None }));
    out.push(AnySculptTest::MultiresSubdivide(SculptMultiresSubdivideTest{ filepath: fp }));
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn generate_matrix() {
        let tests = generate(&[PathBuf::from("sculpt.blend")]);
        assert_eq!(tests.len(), 9 + 3 + 3 + 1 + 1);
        assert_eq!(tests[0].name(), "mesh_draw");
        assert!(tests.iter().any(|t| t.name() == "mesh_smooth_after_reordering"));
        assert!(tests.iter().any(|t| t.name() == "multires_subdivide_2_to_3"));
    }
    #[test] fn stroke_and_scene() {
        assert_eq!(generate_stroke(32).len(), 32);
        let mut scene = prepare_sculpt_scene(SculptMode::Multires, 3);
        prepare_brush(&mut scene, BrushType::ClayStrips);
        assert_eq!(scene.brush.unwrap().label(), "Clay Strips");
    }
}
