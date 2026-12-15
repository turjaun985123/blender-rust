//! Rust port of `intern/cycles/device/cuda/util.h` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/device/cuda/util.h";
pub const ORIGINAL_LINES: u32 = 63;
pub const STATUS: &str = "written";

/// Recorded context push/pop pair.
#[derive(Clone, Debug, PartialEq)]
pub enum ContextAction {
    PushCurrent { device: u32 },
    PopCurrent,
}

/// RAII CUDA context scope: pushes the device context on creation,
/// pops it on drop (recorded here as explicit actions).
#[derive(Clone, Debug, PartialEq)]
pub struct CudaContextScope {
    pub device: u32,
    pub actions: Vec<ContextAction>,
    pub active: bool,
}

impl CudaContextScope {
    pub fn new(device: u32) -> Self {
        Self {
            device,
            actions: vec![ContextAction::PushCurrent { device }],
            active: true,
        }
    }
    pub fn close(&mut self) {
        if self.active {
            self.actions.push(ContextAction::PopCurrent);
            self.active = false;
        }
    }
}

impl Drop for CudaContextScope {
    fn drop(&mut self) {
        self.close();
    }
}

/// Error-check macro behaviour: on a non-success result, record the
/// device error as "<name> in <statement> (<file>:<line>)".
pub fn cuda_device_assert(
    result_is_success: bool,
    error_name: &str,
    statement: &str,
    file: &str,
    line: u32,
) -> Option<String> {
    if result_is_success {
        None
    } else {
        Some(format!("{error_name} in {statement} ({file}:{line})"))
    }
}

/// Fallbacks used when CUDA is linked directly instead of dynloaded.
pub fn cuew_error_string_fallback(result_code: i32) -> String {
    result_code.to_string()
}

pub fn cuew_compiler_version_fallback(cuda_version: i32) -> i32 {
    cuda_version / 100 + (cuda_version % 100) / 10
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scope_and_assert() {
        let mut scope = CudaContextScope::new(3);
        scope.close();
        scope.close();
        assert_eq!(scope.actions.len(), 2);
        assert_eq!(
            cuda_device_assert(false, "CUDA_ERROR_X", "cuInit(0)", "util.cpp", 10).unwrap(),
            "CUDA_ERROR_X in cuInit(0) (util.cpp:10)"
        );
        assert!(cuda_device_assert(true, "", "", "", 0).is_none());
        assert_eq!(cuew_compiler_version_fallback(12040), 124);
    }
}
