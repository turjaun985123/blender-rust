//! Rust mirror of `engines/compositor/compositor_engine.h`.
//! CPU-mirror: the stateless engine pointer that vends instances.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "source/blender/draw/engines/compositor/compositor_engine.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 15;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Stand-in for a created `DrawEngine` instance handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EngineInstance(pub u64);

/// `compositor_engine::Engine : DrawEngine::Pointer` with a single
/// `create_instance()` final override.
#[derive(Debug, Default)]
pub struct Engine {
    next_instance_id: u64,
    live_instances: u32,
}

impl Engine {
    pub fn new() -> Self { Self::default() }
    pub fn create_instance(&mut self) -> EngineInstance {
        self.next_instance_id += 1;
        self.live_instances += 1;
        EngineInstance(self.next_instance_id)
    }
    pub fn destroy_instance(&mut self, _instance: EngineInstance) {
        self.live_instances = self.live_instances.saturating_sub(1);
    }
    pub fn live_instances(&self) -> u32 { self.live_instances }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vends_instances() {
        let mut e = Engine::new();
        let a = e.create_instance();
        let b = e.create_instance();
        assert_ne!(a, b);
        assert_eq!(e.live_instances(), 2);
        e.destroy_instance(a);
        assert_eq!(e.live_instances(), 1);
    }
}
