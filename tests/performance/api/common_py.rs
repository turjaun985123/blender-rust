//! Shared helpers for the performance API.
//! Rust conversion of upstream Blender `tests/performance/api/common.py` (commit 7d892b4e).
//! Self-contained stand-ins replace bpy/gtest/CMake runtime where noted.

pub const ORIGINAL_PATH: &str = "tests/performance/api/common.py";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str = "written";


/// Normalize a device ID by adding `_0` suffix when there is no index.
/// Combined IDs joined with `+` are normalized component-wise.
pub fn normalize_device_id(device_id: &str) -> String {
    device_id.split('+').map(|id| {
        match id.rsplit_once('_') {
            Some((_, suffix)) if !suffix.is_empty() && suffix.chars().all(|c| c.is_ascii_digit()) => id.to_string(),
            _ => format!("{id}_0"),
        }
    }).collect::<Vec<_>>().join("+")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn adds_index() { assert_eq!(normalize_device_id("CUDA"), "CUDA_0"); assert_eq!(normalize_device_id("CPU"), "CPU_0"); }
    #[test] fn keeps_index() { assert_eq!(normalize_device_id("CUDA_1"), "CUDA_1"); }
    #[test] fn combined() { assert_eq!(normalize_device_id("CPU+CUDA"), "CPU_0+CUDA_0"); assert_eq!(normalize_device_id("CPU_0+OPTIX_2"), "CPU_0+OPTIX_2"); }
    #[test] fn non_numeric_suffix() { assert_eq!(normalize_device_id("METAL_GPU"), "METAL_GPU_0"); }
}
