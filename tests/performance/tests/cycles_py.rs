//! CyclesTest performance test.
//! Rust conversion of upstream Blender `tests/performance/tests/cycles.py` (commit 7d892b4e).
//! Self-contained stand-ins replace bpy/gtest/CMake runtime where noted.

pub const ORIGINAL_PATH: &str = "tests/performance/tests/cycles.py";
pub const ORIGINAL_LINES: u32 = 159;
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

#[derive(Clone, Debug, PartialEq)]
pub struct CyclesDevice { pub device_type: String, pub device_index: usize }
pub fn parse_device_id(device_id: &str) -> Vec<CyclesDevice> {
    device_id.split('+').filter(|s| !s.is_empty()).map(|part| {
        match part.rsplit_once('_') {
            Some((t, i)) if i.chars().all(|c| c.is_ascii_digit()) =>
                CyclesDevice{ device_type: t.into(), device_index: i.parse().unwrap_or(0) },
            _ => CyclesDevice{ device_type: part.into(), device_index: 0 },
        }
    }).collect()
}
pub fn result(time: f64, peak_memory: f64) -> Vec<(String,f64)> {
    vec![("time".into(), time), ("peak_memory".into(), peak_memory)]
}
#[derive(Clone, Debug)]
pub struct CyclesTest { pub filepath: PathBuf }
impl CyclesTest {
    pub fn new(filepath: PathBuf) -> Self { Self { filepath } }
    pub fn name(&self) -> String { file_stem(&self.filepath) }
    pub fn category(&self) -> &'static str { "cycles" }
    pub fn use_device(&self) -> bool { true }
    pub fn use_combined_devices(&self) -> bool { true }
    pub fn use_background(&self) -> bool { true }
    pub fn supported_device_types(&self) -> Vec<&'static str> {
        vec!["CPU","CUDA","OPTIX","HIP","METAL","ONEAPI"]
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
    pub fn run(&self, _device_id: &str, _gpu_backend: &str) -> Vec<(String, f64)> { result(stand_in_time(&self.filepath), 0.0) }
}
pub fn generate(filepaths: Vec<PathBuf>) -> Vec<CyclesTest> {
    filepaths.into_iter().map(CyclesTest::new).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn name_category_generate() {
        let tests = generate(vec![PathBuf::from("bench/scene.blend")]);
        assert_eq!(tests.len(), 1);
        assert_eq!(tests[0].name(), "scene");
        assert_eq!(tests[0].category(), "cycles");
        assert_eq!(tests[0].use_device(), true);
        assert_eq!(tests[0].use_background(), true);
        assert!(tests[0].run("CPU", "")[0].1 > 0.0);
    }
}
