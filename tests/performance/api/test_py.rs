//! Abstract performance test and test collection.
//! Rust conversion of upstream Blender `tests/performance/api/test.py` (commit 7d892b4e).
//! Self-contained stand-ins replace bpy/gtest/CMake runtime where noted.

pub const ORIGINAL_PATH: &str = "tests/performance/api/test.py";
pub const ORIGINAL_LINES: u32 = 142;
pub const STATUS: &str = "written";


#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceRef { pub id: String, pub device_type: String }
pub trait Test {
    fn name(&self) -> String;
    fn category(&self) -> String;
    fn use_device(&self) -> bool { false }
    fn supported_device_types(&self) -> Vec<&'static str> { vec!["CPU"] }
    fn use_combined_devices(&self) -> bool { false }
    fn remove_redundant_device_types(&self, devices: Vec<DeviceRef>) -> Vec<DeviceRef> { devices }
    /// Drop HWRT variants when a non-HWRT device of same family exists etc.:
    /// upstream keeps one per base type, preferring non-HWRT.
    fn remove_redundant_hwrt_device_types(&self, devices: Vec<DeviceRef>) -> Vec<DeviceRef> {
        let mut out: Vec<DeviceRef> = Vec::new();
        for d in devices {
            let base = d.device_type.trim_end_matches("_HWRT").to_string();
            if let Some(existing) = out.iter_mut().find(|e| e.device_type.trim_end_matches("_HWRT") == base) {
                if existing.device_type.ends_with("_HWRT") && !d.device_type.ends_with("_HWRT") { *existing = d; }
            } else { out.push(d); }
        }
        out
    }
    fn use_background(&self) -> bool { true }
    fn blender_gpu_arguments(device_id: &str, gpu_backend: &str) -> Vec<String> where Self: Sized {
        let mut args = Vec::new();
        if !gpu_backend.is_empty() { args.push("--gpu-backend".into()); args.push(gpu_backend.into()); }
        if !device_id.is_empty() && device_id != "CPU" { args.push("--gpu-device".into()); args.push(device_id.into()); }
        args
    }
    fn run(&self, device_id: &str, gpu_backend: &str) -> Vec<(String, f64)>;
}
/// fnmatch-style `*`/`?` matching (subset used for name/category filters).
pub fn fnmatch(name: &str, pattern: &str) -> bool {
    fn inner(n: &[u8], p: &[u8]) -> bool {
        if p.is_empty() { return n.is_empty(); }
        match p[0] {
            b'*' => (0..=n.len()).any(|i| inner(&n[i..], &p[1..])),
            b'?' => !n.is_empty() && inner(&n[1..], &p[1..]),
            c => !n.is_empty() && n[0] == c && inner(&n[1..], &p[1..]),
        }
    }
    inner(name.as_bytes(), pattern.as_bytes())
}
pub struct TestCollection { pub tests: Vec<Box<dyn Test>> }
impl TestCollection {
    pub fn new(tests: Vec<Box<dyn Test>>, names_filter: &[&str], categories_filter: &[&str], background_only: bool) -> Self {
        let tests = tests.into_iter().filter(|t| {
            names_filter.iter().any(|p| fnmatch(&t.name(), p))
                && categories_filter.iter().any(|p| fnmatch(&t.category(), p))
                && (!background_only || t.use_background())
        }).collect();
        Self { tests }
    }
    pub fn find(&self, test_name: &str, test_category: &str) -> Option<&dyn Test> {
        self.tests.iter().map(|t| t.as_ref()).find(|t| t.name() == test_name && t.category() == test_category)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    struct Dummy;
    impl Test for Dummy {
        fn name(&self) -> String { "cube".into() }
        fn category(&self) -> String { "cycles".into() }
        fn run(&self, _: &str, _: &str) -> Vec<(String,f64)> { vec![("time".into(), 1.0)] }
    }
    #[test] fn defaults_and_find() {
        let c = TestCollection::new(vec![Box::new(Dummy)], &["*"], &["cyc*"], false);
        assert!(c.find("cube", "cycles").is_some());
        assert!(c.find("cube", "eevee").is_none());
        assert_eq!(Dummy.supported_device_types(), vec!["CPU"]);
        assert!(Dummy.use_background() && !Dummy.use_device());
    }
    #[test] fn hwrt_dedupe() {
        let devs = vec![DeviceRef{id:"a".into(),device_type:"OPTIX_HWRT".into()}, DeviceRef{id:"b".into(),device_type:"OPTIX".into()}];
        let out = Dummy.remove_redundant_hwrt_device_types(devs);
        assert_eq!(out.len(), 1); assert_eq!(out[0].id, "b");
    }
    #[test] fn gpu_args() { assert_eq!(Dummy::blender_gpu_arguments("CUDA_0","opengl"), vec!["--gpu-backend","opengl","--gpu-device","CUDA_0"]); }
}
