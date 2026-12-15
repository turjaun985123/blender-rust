//! `GPUFrameBuffer` wrapper declaration.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime is a named omission in `STATUS`; no upstream C++ is copied.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_framebuffer.hh";
pub const ORIGINAL_LINES: u32 = 37;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing)";

pub const TYPE_NAME: &str = "GPUFrameBuffer";
pub const METHODS: &[&str] = &[
    "bind", "clear", "viewport_set", "viewport_get", "read_color",
    "read_depth",
];
pub const ATTRIBUTES: &[&str] = &["is_bound"];

/// Stand-in framebuffer. `shared_reference` wrappers do not free the
/// underlying framebuffer; the Python reference is tracked on it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BPyGpuFrameBuffer {
    pub alive: bool,
    pub shared_reference: bool,
    pub color_slots: usize,
    pub has_depth: bool,
}
impl BPyGpuFrameBuffer {
    pub fn create(shared_reference: bool) -> Self {
        Self { alive: true, shared_reference, ..Self::default() }
    }
    pub fn check(type_name: &str) -> bool { type_name == TYPE_NAME }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn fb() {
        let f = BPyGpuFrameBuffer::create(true);
        assert!(f.alive && f.shared_reference);
        assert!(BPyGpuFrameBuffer::check("GPUFrameBuffer"));
        assert_eq!(METHODS.len(), 6);
    }
}
