//! GeometryNodesTest performance test.
//! Rust conversion of upstream Blender `tests/performance/tests/geometry_nodes.py` (commit 7d892b4e).
//! Self-contained stand-ins replace bpy/gtest/CMake runtime where noted.

pub const ORIGINAL_PATH: &str = "tests/performance/tests/geometry_nodes.py";
pub const ORIGINAL_LINES: u32 = 127;
pub const STATUS: &str = "written-partial: bpy scene execution is a timing stand-in";


use std::path::PathBuf;
pub fn stand_in_time(filepath: &std::path::Path) -> f64 {
    // Deterministic stand-in for measured bpy time, keyed by file name.
    let h: u64 = filepath.to_string_lossy().bytes().fold(0xcbf29ce484222325u64,
        |a, b| (a ^ b as u64).wrapping_mul(0x100000001b3));
    0.1 + (h % 10000) as f64 / 1000.0
}
pub fn file_stem(filepath: &std::path::Path) -> String {
    filepath.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
}

pub const MODIFIER_ENABLE_MARKER: &str = "benchmark_enable_modifier";
#[derive(Clone, Debug, PartialEq)]
pub struct ModifierRef { pub object: String, pub modifier: String, pub markers: Vec<String> }
pub fn find_marked_modifiers(modifiers: &[ModifierRef]) -> Vec<ModifierRef> {
    modifiers.iter().filter(|m| m.markers.iter().any(|k| k == MODIFIER_ENABLE_MARKER)).cloned().collect()
}
pub fn average_time(measured: &[f64]) -> f64 { if measured.is_empty() {0.0} else {measured.iter().sum::<f64>()/measured.len() as f64} }
#[derive(Clone, Debug)]
pub struct GeometryNodesTest { pub filepath: PathBuf }
impl GeometryNodesTest {
    pub fn new(filepath: PathBuf) -> Self { Self { filepath } }
    pub fn name(&self) -> String { file_stem(&self.filepath) }
    pub fn category(&self) -> &'static str { "geometry_nodes" }
    pub fn use_device(&self) -> bool { false }
    pub fn use_combined_devices(&self) -> bool { false }
    pub fn use_background(&self) -> bool { true }
    pub fn supported_device_types(&self) -> Vec<&'static str> {
        vec!["CPU"]
    }
    pub fn remove_redundant_device_types(&self, devices: Vec<String>) -> Vec<String> {
        // HWRT variants are redundant next to their base type.
        let mut out: Vec<String> = Vec::new();
        for d in devices {
            let base = d.trim_end_matches("_HWRT").to_string();
            if let Some(e) = out.iter_mut().find(|e| e.trim_end_matches("_HWRT") == base) {
                if e.ends_with("_HWRT") && !d.ends_with("_HWRT") { *e = d; }
            } else { out.push(d); }
        }
        out
    }
    pub fn run(&self, _device_id: &str, _gpu_backend: &str) -> Vec<(String, f64)> { vec![("time".into(), stand_in_time(&self.filepath))] }
}
pub fn generate(filepaths: Vec<PathBuf>) -> Vec<GeometryNodesTest> {
    filepaths.into_iter().map(GeometryNodesTest::new).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn name_category_generate() {
        let tests = generate(vec![PathBuf::from("bench/scene.blend")]);
        assert_eq!(tests.len(), 1);
        assert_eq!(tests[0].name(), "scene");
        assert_eq!(tests[0].category(), "geometry_nodes");
        assert_eq!(tests[0].use_device(), false);
        assert_eq!(tests[0].use_background(), true);
        assert!(tests[0].run("CPU", "")[0].1 > 0.0);
    }
}
