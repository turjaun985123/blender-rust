//! Rust port of `intern/cycles/device/cuda/util.cpp` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/device/cuda/util.cpp";
pub const ORIGINAL_LINES: u32 = 49;
pub const STATUS: &str = "written";

/// Recorded backend action for context scope lifetime.
#[derive(Clone, Debug, PartialEq)]
pub enum UtilAction {
    PushCurrentContext { device: u32 },
    PopCurrentContext,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CudaContextScope {
    pub device: u32,
    pub actions: Vec<UtilAction>,
}

impl CudaContextScope {
    pub fn new(device: u32) -> Self {
        Self { device, actions: vec![UtilAction::PushCurrentContext { device }] }
    }
    pub fn destroy(&mut self) {
        self.actions.push(UtilAction::PopCurrentContext);
    }
}

/// Without dynload, the error string is just the numeric code.
pub fn cuew_error_string(result_code: i32) -> String {
    result_code.to_string()
}

/// Compiler path baked in at build time when not dynloading.
pub fn cuew_compiler_path(configured_path: &str) -> &str {
    configured_path
}

/// Compiler version derived from the CUDA version macro:
/// major*10 + minor (e.g. 12040 -> 124).
pub fn cuew_compiler_version(cuda_version: i32) -> i32 {
    cuda_version / 100 + (cuda_version % 100) / 10
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn util_fallbacks() {
        let mut scope = CudaContextScope::new(1);
        scope.destroy();
        assert_eq!(scope.actions.len(), 2);
        assert_eq!(cuew_error_string(999), "999");
        assert_eq!(cuew_compiler_path("/usr/local/cuda/bin/nvcc"), "/usr/local/cuda/bin/nvcc");
        assert_eq!(cuew_compiler_version(9020), 92);
    }
}
