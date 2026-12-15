//! Rust mirror of `source/blender/gpu/opengl/gl_uniform_buffer.hh`.
//! Self-contained; not module-wired. Written, not run (write-only program).
pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_uniform_buffer.hh";
pub const ORIGINAL_LINES: u32 = 43;
pub const STATUS: &str = "written";

pub type GlUint = u32;

/// Declaration mirror of `GLUniformBuf`; behaviour in the `.cc` mirror.
#[derive(Clone, Debug)]
pub struct GlUniformBufDecl {
    /// Slot currently bound to; -1 if not bound.
    pub slot: i32,
    pub ubo_id: GlUint,
    pub size_in_bytes: usize,
    pub name: String,
    pub has_cpu_data: bool,
}
impl GlUniformBufDecl {
    pub fn new(size: usize, name: &str) -> Self {
        Self { slot: -1, ubo_id: 0, size_in_bytes: size, name: name.into(), has_cpu_data: false }
    }
    pub fn is_initialized(&self) -> bool { self.ubo_id != 0 }
    pub fn is_bound(&self) -> bool { self.slot >= 0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn starts_unbound_and_uncreated() {
        // Creation is deferred so allocation can happen on any thread.
        let b = GlUniformBufDecl::new(256, "ubo");
        assert_eq!(b.slot, -1);
        assert!(!b.is_initialized());
        assert!(!b.is_bound());
    }
}
