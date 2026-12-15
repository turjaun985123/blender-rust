//! Rust port of upstream Blender file `intern/cycles/kernel/device/oneapi/context_end.h` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/oneapi/context_end.h";
pub const ORIGINAL_LINES: u32 = 11;
pub const STATUS: &str = "written";

/// End of ONEAPIKernelContext: kernel_data / kernel_integrator_state
/// redirect through the kernel_params pointer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Redirect { KernelData, KernelIntegratorState }
impl Redirect {
    pub fn macro_name(self) -> &'static str {
        match self { Self::KernelData => "kernel_data",
                     Self::KernelIntegratorState => "kernel_integrator_state" }
    }
    pub fn expansion(self) -> &'static str {
        match self { Self::KernelData => "(kernel_params->data)",
                     Self::KernelIntegratorState => "(kernel_params->integrator_state)" }
    }
    pub const ALL: [Redirect; 2] = [Self::KernelData, Self::KernelIntegratorState];
}
pub fn expand(macro_name: &str) -> Option<&'static str> {
    Redirect::ALL.iter().find(|r| r.macro_name() == macro_name).map(|r| r.expansion())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn redirects() {
        assert_eq!(expand("kernel_integrator_state"),
                   Some("(kernel_params->integrator_state)"));
    }
}
