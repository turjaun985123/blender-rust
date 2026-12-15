//! Rust port of `intern/cycles/device/cpu/kernel_function.h` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/device/cpu/kernel_function.h";
pub const ORIGINAL_LINES: u32 = 71;
pub const STATUS: &str = "written";

/// Microarchitecture variant chosen for a kernel function.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Uarch {
    Default,
    Avx2,
}

impl Uarch {
    pub fn name(&self) -> &'static str {
        match self {
            Uarch::Default => "default",
            Uarch::Avx2 => "AVX2",
        }
    }
}

/// Wrapper routing calls to the best per-microarchitecture variant:
/// AVX2 only when the optimized kernel was compiled in, debug flags
/// allow it, and the CPU supports it.
#[derive(Clone, Debug, PartialEq)]
pub struct CpuKernelFunction<F> {
    kernel: Option<F>,
    uarch: Uarch,
}

impl<F> CpuKernelFunction<F> {
    pub fn new(
        kernel_default: F,
        kernel_avx2: F,
        optimized_avx2_compiled: bool,
        debug_allows_avx2: bool,
        cpu_supports_avx2: bool,
    ) -> Self {
        if optimized_avx2_compiled && debug_allows_avx2 && cpu_supports_avx2 {
            Self { kernel: Some(kernel_avx2), uarch: Uarch::Avx2 }
        } else {
            Self { kernel: Some(kernel_default), uarch: Uarch::Default }
        }
    }
    pub fn get_uarch_name(&self) -> &'static str {
        self.uarch.name()
    }
    pub fn uarch(&self) -> Uarch {
        self.uarch
    }
    pub fn is_set(&self) -> bool {
        self.kernel.is_some()
    }
}

impl<Args, R> CpuKernelFunction<fn(Args) -> R> {
    pub fn call(&self, args: Args) -> R {
        let kernel = self.kernel.expect("kernel function must be set");
        kernel(args)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn add_one(x: i32) -> i32 {
        x + 1
    }
    fn add_two(x: i32) -> i32 {
        x + 2
    }
    #[test]
    fn avx2_only_when_all_gates_pass() {
        let f = CpuKernelFunction::new(add_one as fn(i32) -> i32, add_two, true, true, true);
        assert_eq!(f.get_uarch_name(), "AVX2");
        assert_eq!(f.call(10), 12);
        for gates in [(false, true, true), (true, false, true), (true, true, false)] {
            let f = CpuKernelFunction::new(add_one as fn(i32) -> i32, add_two, gates.0, gates.1, gates.2);
            assert_eq!(f.uarch(), Uarch::Default);
            assert_eq!(f.call(10), 11);
        }
    }
}
