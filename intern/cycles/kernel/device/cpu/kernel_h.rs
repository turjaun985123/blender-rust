//! Rust port of upstream Blender file `intern/cycles/kernel/device/cpu/kernel.h` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/cpu/kernel.h";
pub const ORIGINAL_LINES: u32 = 41;
pub const STATUS: &str = "written";

/// CPU kernel interface: symbol naming and the host-facing entry points,
/// declared for both the baseline and AVX2 architectures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arch { Cpu, CpuAvx2 }
impl Arch {
    pub fn name(self) -> &'static str { match self { Self::Cpu => "cpu", Self::CpuAvx2 => "cpu_avx2" } }
    pub const ALL: [Arch; 2] = [Arch::Cpu, Arch::CpuAvx2];
}
pub fn kernel_name_join(x: &str, y: &str, z: &str) -> String { format!("{x}_{y}_{z}") }
pub fn kernel_function_full_name(arch: Arch, name: &str) -> String {
    kernel_name_join("kernel", arch.name(), name)
}
#[derive(Clone, Debug, Default)]
pub struct KernelGlobalsCpu {
    pub data: Vec<u8>, pub arrays: std::collections::BTreeMap<String, usize>,
    pub osl_memory: Vec<u8>,
}
impl KernelGlobalsCpu {
    pub fn new() -> Self { Self::default() }
    pub fn kernel_osl_use(&self) -> bool { !self.osl_memory.is_empty() }
    pub fn kernel_osl_memory(&mut self) -> &mut [u8] { &mut self.osl_memory }
    /// Only the "data" constant block is copied by name; anything else
    /// asserted in the original.
    pub fn kernel_const_copy(&mut self, name: &str, host: &[u8]) -> bool {
        if name == "data" { self.data = host.to_vec(); true } else { false }
    }
    pub fn kernel_global_memory_copy(&mut self, name: &str, size: usize) {
        self.arrays.insert(name.to_string(), size);
    }
}
pub fn kernel_globals_create() -> Box<KernelGlobalsCpu> { Box::new(KernelGlobalsCpu::new()) }
pub fn kernel_globals_free(_kg: Box<KernelGlobalsCpu>) {}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn interface() {
        assert_eq!(kernel_function_full_name(Arch::CpuAvx2, "integrator_megakernel"),
                   "kernel_cpu_avx2_integrator_megakernel");
        let mut kg = kernel_globals_create();
        assert!(kg.kernel_const_copy("data", &[1, 2, 3]));
        assert!(!kg.kernel_const_copy("objects", &[1]));
        kg.kernel_global_memory_copy("objects", 7);
        assert_eq!(kg.arrays["objects"], 7);
        assert!(!kg.kernel_osl_use());
        kernel_globals_free(kg);
    }
}
