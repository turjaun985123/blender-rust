//! `gpu.compute` module: compute dispatch.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and live GPU backend are named omissions in `STATUS`; no
//! upstream C++ is copied.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_compute.cc";
pub const ORIGINAL_LINES: u32 = 162;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing); live GPU backend calls (GPU_compute_dispatch, GPU_memory_barrier, GPU_max_work_group_count)";

pub const MODULE_NAME: &str = "gpu.compute";
pub const METHODS: &[&str] = &["dispatch"];
pub const KEYWORDS: &[&str] = &["shader", "groups_x_len", "groups_y_len", "groups_z_len"];
/// Barrier bits ORed after dispatch upstream (symbolic; values live in
/// the GPU state header).
pub const BARRIERS: &[&str] = &[
    "GPU_BARRIER_TEXTURE_FETCH", "GPU_BARRIER_SHADER_IMAGE_ACCESS",
    "GPU_BARRIER_SHADER_STORAGE",
];

/// A validated dispatch request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dispatch { pub groups: [i32; 3] }
/// `dispatch(shader, groups_x_len, groups_y_len, groups_z_len)`: requires
/// GPU init and a `GPUShader`; each group count is checked against the
/// per-dimension maximum, reporting requested and maximum on failure.
/// Note upstream quirk: when argument parsing itself fails, the function
/// still returns `None` with the parse error left set.
pub fn dispatch(gpu_is_init: bool, shader_type: &str, groups: [i32; 3],
                max_work_group_count: [i32; 3]) -> Result<Dispatch, String> {
    if !gpu_is_init {
        return Err("GPU functions for drawing requires the gpu module to be \
                    initialized. See gpu.init.".to_string());
    }
    if shader_type != "GPUShader" {
        return Err(format!("Expected a GPUShader, got {shader_type}"));
    }
    for (axis, name) in ["groups_x_len", "groups_y_len", "groups_z_len"].iter().enumerate() {
        if groups[axis] > max_work_group_count[axis] {
            return Err(format!(
                "{name} ({}) exceeds maximum supported value \
                 (max work group count: {})",
                groups[axis], max_work_group_count[axis]));
        }
    }
    Ok(Dispatch { groups })
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn dispatch_checks() {
        assert!(dispatch(false, "GPUShader", [1, 1, 1], [8, 8, 8]).is_err());
        assert_eq!(dispatch(true, "int", [1, 1, 1], [8, 8, 8]).unwrap_err(),
                   "Expected a GPUShader, got int");
        assert_eq!(dispatch(true, "GPUShader", [9, 1, 1], [8, 8, 8]).unwrap_err(),
                   "groups_x_len (9) exceeds maximum supported value \
                    (max work group count: 8)");
        assert_eq!(dispatch(true, "GPUShader", [2, 3, 4], [8, 8, 8]).unwrap().groups,
                   [2, 3, 4]);
    }
}
