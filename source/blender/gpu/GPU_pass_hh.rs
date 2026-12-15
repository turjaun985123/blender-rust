//! Rust port of upstream Blender file `source/blender/gpu/GPU_pass.hh`.
//! Upstream commit: 7d892b4e. Compiled material pass lifecycle and the pass cache.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_pass.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 52;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: shader generation from node graph and async compilation omitted";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum PassStatus { #[default] Failed = 0, Queued = 1, Success = 2 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum MaterialEngine { #[default] Eevee = 0, Compositor = 1 }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PassAction {
    Generate { debug_name: String, engine: MaterialEngine, deferred: bool,
               optimize_graph: bool },
    EnsureReady,
    Acquire,
    Release,
    CacheInit,
    CacheUpdate,
    CacheWaitForAll,
    CacheFree,
}

/// One compiled pass: refcounted, with compilation state.
#[derive(Clone, Debug)]
pub struct GpuPass {
    pub debug_name: String,
    pub engine: MaterialEngine,
    pub status: PassStatus,
    pub should_optimize: bool,
    pub shader_id: Option<u32>,
    pub refcount: u32,
    pub compilation_timestamp: u64,
    pub actions: Vec<PassAction>,
}
impl GpuPass {
    pub fn generate(debug_name: &str, engine: MaterialEngine,
                    deferred_compilation: bool, optimize_graph: bool,
                    timestamp: u64) -> Self {
        Self {
            debug_name: debug_name.to_string(), engine,
            status: if deferred_compilation { PassStatus::Queued }
                    else { PassStatus::Success },
            should_optimize: optimize_graph,
            shader_id: if deferred_compilation { None } else { Some(1) },
            refcount: 1, compilation_timestamp: timestamp,
            actions: vec![PassAction::Generate {
                debug_name: debug_name.to_string(), engine,
                deferred: deferred_compilation, optimize_graph }],
        }
    }
    pub fn status(&self) -> PassStatus { self.status }
    pub fn should_optimize(&self) -> bool { self.should_optimize }
    /// Block until compilation finishes (mirror: completes instantly).
    pub fn ensure_its_ready(&mut self) {
        if self.status == PassStatus::Queued {
            self.status = PassStatus::Success;
            self.shader_id = Some(1);
        }
        self.actions.push(PassAction::EnsureReady);
    }
    pub fn shader_get(&self) -> Option<u32> { self.shader_id }
    pub fn acquire(&mut self) {
        self.refcount += 1;
        self.actions.push(PassAction::Acquire);
    }
    /// Returns true when the last reference went away.
    pub fn release(&mut self) -> bool {
        self.refcount = self.refcount.saturating_sub(1);
        self.actions.push(PassAction::Release);
        self.refcount == 0
    }
    pub fn compilation_timestamp(&self) -> u64 { self.compilation_timestamp }
}

/// Global pass cache bookkeeping (compilation counter + lifecycle).
#[derive(Clone, Debug, Default)]
pub struct PassCache {
    pub global_compilation_count: u64,
    pub initialized: bool,
    pub pending: u32,
    pub actions: Vec<PassAction>,
}
impl PassCache {
    pub fn init(&mut self) {
        self.initialized = true;
        self.actions.push(PassAction::CacheInit);
    }
    pub fn update(&mut self) {
        self.actions.push(PassAction::CacheUpdate);
    }
    pub fn wait_for_all(&mut self) {
        self.pending = 0;
        self.actions.push(PassAction::CacheWaitForAll);
    }
    pub fn free(&mut self) {
        self.initialized = false;
        self.pending = 0;
        self.actions.push(PassAction::CacheFree);
    }
    pub fn note_compilation(&mut self) { self.global_compilation_count += 1; }
    pub fn global_compilation_count(&self) -> u64 { self.global_compilation_count }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pass_lifecycle() {
        let mut pass = GpuPass::generate("m", MaterialEngine::Eevee, true, true, 7);
        assert_eq!(pass.status(), PassStatus::Queued);
        assert!(pass.should_optimize());
        pass.ensure_its_ready();
        assert_eq!(pass.status(), PassStatus::Success);
        assert!(pass.shader_get().is_some());
        pass.acquire();
        assert!(!pass.release());
        assert!(pass.release());
        let mut cache = PassCache::default();
        cache.init();
        cache.note_compilation();
        assert_eq!(cache.global_compilation_count(), 1);
        cache.free();
        assert!(!cache.initialized);
    }
}
