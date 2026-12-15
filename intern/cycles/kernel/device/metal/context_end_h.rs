//! Rust port of upstream Blender file `intern/cycles/kernel/device/metal/context_end.h` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/metal/context_end.h";
pub const ORIGINAL_LINES: u32 = 14;
pub const STATUS: &str = "written";

/// End of MetalKernelContext: kernel_data and kernel_integrator_state
/// redirect into the context's launch params.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Redirect { KernelData, KernelIntegratorState }
impl Redirect {
    pub fn macro_name(self) -> &'static str {
        match self { Self::KernelData => "kernel_data",
                     Self::KernelIntegratorState => "kernel_integrator_state" }
    }
    pub fn expansion(self) -> &'static str {
        match self { Self::KernelData => "context.launch_params_metal.data",
                     Self::KernelIntegratorState =>
                         "context.launch_params_metal.integrator_state" }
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
        assert_eq!(expand("kernel_data"), Some("context.launch_params_metal.data"));
        assert_eq!(expand("kernel_data_fetch"), None);
    }
}
