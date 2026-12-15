//! Test devices and machine description.
//! Rust conversion of upstream Blender `tests/performance/api/device.py` (commit 7d892b4e).
//! Self-contained stand-ins replace bpy/gtest/CMake runtime where noted.

pub const ORIGINAL_PATH: &str = "tests/performance/api/device.py";
pub const ORIGINAL_LINES: u32 = 160;
pub const STATUS: &str = "written-partial: GPU enumeration via injected probe results, OS CPU probing simplified";


#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestDevice {
    pub device_type: String, pub id: String, pub name: String,
    pub cpu: String, pub operating_system: String,
}
impl TestDevice {
    pub fn new(device_type: &str, id: &str, name: &str, cpu: &str, os: &str) -> Self {
        Self { device_type: device_type.into(), id: id.into(), name: name.into(), cpu: cpu.into(), operating_system: os.into() }
    }
}
/// Parse `model name` from /proc/cpuinfo content.
pub fn cpu_name_from_cpuinfo(content: &str) -> Option<String> {
    content.lines().find_map(|l| {
        let (k, v) = l.split_once(':')?;
        if k.trim() == "model name" { Some(v.trim().to_string()) } else { None }
    })
}
pub fn get_cpu_name() -> String {
    if let Ok(content) = std::fs::read_to_string("/proc/cpuinfo") {
        if let Some(name) = cpu_name_from_cpuinfo(&content) { return name; }
    }
    std::env::var("PROCESSOR_IDENTIFIER").unwrap_or_else(|_| "Unknown CPU".into())
}
#[derive(Clone, Debug, Default)]
pub struct GpuProbeEntry { pub device_type: String, pub id: String, pub name: String }
/// Cycles GPU devices from probe dicts (stand-in for run_in_blender query).
pub fn get_gpu_device_cycles(probe: &[GpuProbeEntry]) -> Vec<GpuProbeEntry> { probe.to_vec() }
/// Backend (Eevee/OpenGL/Vulkan) GPU devices; empty when probe failed.
pub fn get_gpu_device_backend(probe: Option<&[GpuProbeEntry]>) -> Vec<GpuProbeEntry> {
    probe.map(|p| p.to_vec()).unwrap_or_default()
}
pub fn get_gpu_devices(cycles: &[GpuProbeEntry], backend: &[GpuProbeEntry], cpu: &str, os: &str) -> Vec<TestDevice> {
    let mut seen = std::collections::HashSet::new(); let mut out = Vec::new();
    for e in cycles.iter().chain(backend) {
        if seen.insert(e.id.clone()) { out.push(TestDevice::new(&e.device_type, &e.id, &e.name, cpu, os)); }
    }
    out
}
#[derive(Clone, Debug)]
pub struct TestMachine { pub devices: Vec<TestDevice>, pub has_gpus: bool }
impl TestMachine {
    pub fn new(cpu: &str, os: &str, gpus: Vec<TestDevice>, need_gpus: bool) -> Self {
        let mut devices = vec![TestDevice::new("CPU", "CPU", cpu, cpu, os)];
        if need_gpus { devices.extend(gpus); }
        Self { devices, has_gpus: need_gpus }
    }
    pub fn cpu_device(&self) -> &TestDevice { &self.devices[0] }
}
pub fn combine_devices(devices: &[TestDevice]) -> TestDevice {
    let join = |f: fn(&TestDevice) -> &str| devices.iter().map(f).collect::<Vec<_>>().join("+");
    TestDevice {
        device_type: join(|d| &d.device_type), id: join(|d| &d.id), name: join(|d| &d.name),
        cpu: devices.first().map(|d| d.cpu.clone()).unwrap_or_default(),
        operating_system: devices.first().map(|d| d.operating_system.clone()).unwrap_or_default(),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn cpuinfo() { assert_eq!(cpu_name_from_cpuinfo("model name : Ryzen 5\n").as_deref(), Some("Ryzen 5")); }
    #[test] fn combine() {
        let a = TestDevice::new("CPU","CPU","cpu","cpu","Linux");
        let b = TestDevice::new("CUDA","CUDA_0","gpu","cpu","Linux");
        let c = combine_devices(&[a,b]);
        assert_eq!(c.device_type, "CPU+CUDA"); assert_eq!(c.id, "CPU+CUDA_0");
    }
    #[test] fn machine_cpu_first() {
        let m = TestMachine::new("cpu","Linux",vec![],false);
        assert_eq!(m.cpu_device().id, "CPU"); assert!(!m.has_gpus);
    }
    #[test] fn gpu_dedupe() {
        let e = GpuProbeEntry{device_type:"CUDA".into(),id:"CUDA_0".into(),name:"g".into()};
        assert_eq!(get_gpu_devices(&[e.clone()],&[e],"cpu","Linux").len(),1);
    }
}
