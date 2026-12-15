//! Rust mirror of `source/blender/draw/engines/eevee/eevee_engine.h` (Eevee draw engine).
//!
//! CPU-mirror conversion: descriptors, tables and host-side logic over
//! stand-in types. No GPU objects are created here; where the original
//! dispatches GPU work, this file records the pass/resource descriptor
//! and the CPU-side state transitions around it.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_engine.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 27;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered viewport engine type name (DRW_engine_viewport_eevee_type).
pub const ENGINE_TYPE_NAME: &str = "BLENDER_EEVEE_NEXT";
pub const ENGINE_LABEL: &str = "Eevee";

/// Stand-in for a created draw-engine instance handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EngineInstance { pub id: u64 }

/// Mirror of `eevee::Engine : DrawEngine::Pointer`.
/// The pointer object is stateless; it only vends instances and frees
/// process-wide static data (shader libraries) on shutdown.
#[derive(Debug, Default)]
pub struct Engine {
    next_instance_id: u64,
    static_freed: bool,
    live_instances: u32,
}
impl Engine {
    pub fn new() -> Self { Self::default() }
    /// `create_instance()` final override.
    pub fn create_instance(&mut self) -> EngineInstance {
        self.next_instance_id += 1;
        self.live_instances += 1;
        self.static_freed = false;
        EngineInstance { id: self.next_instance_id }
    }
    pub fn destroy_instance(&mut self, _inst: EngineInstance) {
        self.live_instances = self.live_instances.saturating_sub(1);
    }
    /// `free_static()`: releases shared static resources. Idempotent,
    /// and refused (returns false) while instances are still live,
    /// matching the original's assumption of a quiescent shutdown.
    pub fn free_static(&mut self) -> bool {
        if self.live_instances > 0 { return false; }
        self.static_freed = true;
        true
    }
    pub fn static_freed(&self) -> bool { self.static_freed }
    pub fn live_instances(&self) -> u32 { self.live_instances }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn instance_lifecycle() {
        let mut e = Engine::new();
        let a = e.create_instance();
        let b = e.create_instance();
        assert_ne!(a.id, b.id);
        assert!(!e.free_static());
        e.destroy_instance(a); e.destroy_instance(b);
        assert!(e.free_static());
        assert!(e.free_static());
    }
}
