//! Rust mirror of `source/blender/gpu/opengl/gl_work_in_flight.hh`.
//! Self-contained; not module-wired. Written, not run (write-only program).
pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_work_in_flight.hh";
pub const ORIGINAL_LINES: u32 = 33;
pub const STATUS: &str = "written";

/// Stand-in for a `GLsync` fence handle; 0 is the null fence.
pub type GlSync = u64;
pub const GL_SYNC_GPU_COMMANDS_COMPLETE: u32 = 0x9117;
pub const GL_SYNC_FLUSH_COMMANDS_BIT: u32 = 0x0000_0001;
pub const GL_TIMEOUT_EXPIRED: u32 = 0x911B;
pub const GL_ALREADY_SIGNALED: u32 = 0x911A;
pub const GL_CONDITION_SATISFIED: u32 = 0x911C;
pub const GL_WAIT_FAILED: u32 = 0x911D;

/// Declaration mirror of `GLWorkInFlight`: a ring of async fences, one
/// slot per unit of work allowed in flight. Behaviour is in the `.cc`
/// mirror.
#[derive(Clone, Debug)]
pub struct GlWorkInFlightDecl {
    pub work_index: usize,
    pub async_fences: Vec<GlSync>,
}
impl GlWorkInFlightDecl {
    pub fn new(max_in_flight: u32) -> Self {
        Self { work_index: 0, async_fences: vec![0; max_in_flight as usize] }
    }
    pub fn max_in_flight(&self) -> usize { self.async_fences.len() }
    pub fn pending_fences(&self) -> usize {
        self.async_fences.iter().filter(|&&f| f != 0).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ring_starts_empty() {
        let w = GlWorkInFlightDecl::new(3);
        assert_eq!(w.max_in_flight(), 3);
        assert_eq!(w.pending_fences(), 0);
        assert_eq!(w.work_index, 0);
    }
}
