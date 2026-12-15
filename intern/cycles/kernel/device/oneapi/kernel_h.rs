//! Rust port of upstream Blender file `intern/cycles/kernel/device/oneapi/kernel.h` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/oneapi/kernel.h";
pub const ORIGINAL_LINES: u32 = 75;
pub const STATUS: &str = "written";

/// oneAPI kernel library interface (extern "C" exports).
#[derive(Clone, Debug, Default)]
pub struct KernelContext {
    pub has_queue: bool, pub kernel_params_present: bool, pub scene_max_shaders: i32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OneapiKernelInfo {
    pub max_work_group_size: usize, pub max_sub_group_size: u32,
    pub max_num_work_groups: usize,
}
impl OneapiKernelInfo {
    pub fn is_known(&self) -> bool { self.max_work_group_size > 0 }
    /// Work-group size must fit the compiled kernel limit.
    pub fn accepts_work_group(&self, size: usize) -> bool {
        size > 0 && (self.max_work_group_size == 0 || size <= self.max_work_group_size)
    }
}
pub type OneapiErrorCallback = fn(&str);
#[derive(Default)]
pub struct ErrorCallback { pub callback: Option<OneapiErrorCallback>, pub last_error: String }
impl ErrorCallback {
    pub fn set(&mut self, cb: Option<OneapiErrorCallback>) { self.callback = cb; }
    pub fn report(&mut self, message: &str) {
        self.last_error = message.to_string();
        if let Some(cb) = self.callback { cb(message); }
    }
}
pub const EXPORTS: &[&str] = &[
    "oneapi_run_test_kernel", "oneapi_zero_memory_on_device", "oneapi_set_error_cb",
    "oneapi_enqueue_kernel", "oneapi_load_kernels",
];
pub fn export_visibility(windows: bool, building_library: bool) -> &'static str {
    if windows { if building_library { "dllexport" } else { "dllimport" } }
    else { "visibility(default)" }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn interface() {
        assert_eq!(EXPORTS.len(), 5);
        assert_eq!(export_visibility(true, true), "dllexport");
        assert_eq!(export_visibility(false, false), "visibility(default)");
        let info = OneapiKernelInfo { max_work_group_size: 256, ..Default::default() };
        assert!(info.accepts_work_group(128) && !info.accepts_work_group(512));
    }
}
