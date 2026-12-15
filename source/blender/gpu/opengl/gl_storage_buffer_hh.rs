//! Rust mirror of `source/blender/gpu/opengl/gl_storage_buffer.hh`.
//! Self-contained; not module-wired. Written, not run (write-only program).
pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_storage_buffer.hh";
pub const ORIGINAL_LINES: u32 = 58;
pub const STATUS: &str = "written";

pub type GlUint = u32;
pub type GlSync = u64;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GpuUsageType {
    #[default]
    Invalid,
    Stream,
    Dynamic,
    Static,
    DeviceOnly,
}

/// Declaration mirror of `GLStorageBuf`, including the persistent-mapped
/// readback state; behaviour in the `.cc` mirror.
#[derive(Clone, Debug)]
pub struct GlStorageBufDecl {
    /// Slot currently bound to; -1 if not bound.
    pub slot: i32,
    pub ssbo_id: GlUint,
    pub usage: GpuUsageType,
    pub read_ssbo_id: GlUint,
    pub read_fence: GlSync,
    pub has_persistent_ptr: bool,
    pub alloc_size_in_bytes: usize,
    pub size_in_bytes: usize,
    pub name: String,
}
impl GlStorageBufDecl {
    pub fn new(size: usize, usage: GpuUsageType, name: &str) -> Self {
        Self { slot: -1, ssbo_id: 0, usage, read_ssbo_id: 0, read_fence: 0,
               has_persistent_ptr: false, alloc_size_in_bytes: 0,
               size_in_bytes: size, name: name.into() }
    }
    pub fn is_initialized(&self) -> bool { self.ssbo_id != 0 }
    pub fn readback_pending(&self) -> bool { self.read_fence != 0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deferred_creation() {
        let b = GlStorageBufDecl::new(128, GpuUsageType::Dynamic, "ssbo");
        assert!(!b.is_initialized());
        assert!(!b.readback_pending());
        assert_eq!(b.slot, -1);
    }
}
