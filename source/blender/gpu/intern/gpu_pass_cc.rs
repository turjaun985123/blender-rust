//! Material passes and their cache: codegen hash keying per engine and
//! optimization variant, deferred/async compilation, refcounting with
//! garbage collection of orphaned passes, and sampler-count validation.
//!
//! Shader compilation is recorded as actions; time is supplied by callers
//! so the state machine is deterministic.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_pass.cc";
pub const ORIGINAL_LINES: u32 = 434;
pub const STATUS: &str = "written-partial: async shader compilation workers are recorded as actions";

use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PassHandle(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ShaderHandle(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PassStatus { Queued, Success, Failed }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MaterialEngine { Eevee, Compositor, Overlay }

pub const OPTIMIZATION_DELAY_SECONDS: f64 = 10.0;
pub const GC_DELAY_SECONDS: f64 = 60.0;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    GeneratePass { hash: u64, optimization: bool },
    CompileAsync { pass: PassHandle },
    CompileSync { pass: PassHandle },
    CancelAsync { pass: PassHandle },
    FreeShader(ShaderHandle),
    CompilerPause,
    CompilerResume,
    CompilerWaitAll,
    ValidationError { samplers: usize, limit: usize },
}

#[derive(Debug)]
pub struct GpuPass {
    pub handle: PassHandle,
    pub hash: u64,
    pub engine: MaterialEngine,
    pub is_optimization: bool,
    pub shader: Option<ShaderHandle>,
    pub status: PassStatus,
    pub refcount: i32,
    pub creation_timestamp: f64,
    pub gc_timestamp: f64,
    pub compilation_timestamp: u64,
    pub should_optimize: bool,
    pub sampler_count: usize,
    async_pending: bool,
}
impl GpuPass {
    fn new(handle: PassHandle, hash: u64, engine: MaterialEngine,
           is_optimization: bool, should_optimize: bool,
           sampler_count: usize, now: f64) -> Self {
        Self { handle, hash, engine, is_optimization, shader: None,
            status: PassStatus::Queued, refcount: 1,
            creation_timestamp: now, gc_timestamp: now,
            compilation_timestamp: 0, should_optimize, sampler_count,
            async_pending: false }
    }
    fn ready_to_compile(&self, now: f64) -> bool {
        !self.async_pending
            && self.status == PassStatus::Queued
            && self.refcount > 0
            && (!self.is_optimization
                || self.creation_timestamp + OPTIMIZATION_DELAY_SECONDS <= now)
    }
    fn collectable(&self, now: f64) -> bool {
        self.refcount <= 0 && self.gc_timestamp + GC_DELAY_SECONDS <= now
    }
}

pub fn validate_pass(sampler_count: usize, max_textures: usize) -> bool {
    sampler_count <= max_textures
}

#[derive(Debug, Default)]
pub struct PassCache {
    passes: HashMap<(MaterialEngine, bool, u64), GpuPass>,
    next_handle: u64,
    next_shader: u32,
    pub global_compilation_count: u64,
    pub max_textures: usize,
    initialized: bool,
    pub actions: Vec<Action>,
}
impl PassCache {
    pub fn new(max_textures: usize) -> Self {
        Self { next_handle: 1, next_shader: 1, max_textures, ..Default::default() }
    }
    pub fn cache_init(&mut self) { self.initialized = true; }
    pub fn is_initialized(&self) -> bool { self.initialized }

    /// Generate (or fetch) the pass for a codegen hash. The caller becomes
    /// a user of the returned pass.
    pub fn generate_pass(&mut self, engine: MaterialEngine, hash: u64,
                         should_optimize: bool, sampler_count: usize,
                         deferred: bool, is_optimization: bool,
                         now: f64) -> PassHandle {
        let key = (engine, is_optimization, hash);
        if let Some(pass) = self.passes.get_mut(&key) {
            pass.refcount += 1;
            pass.gc_timestamp = now;
            return pass.handle;
        }
        let handle = PassHandle(self.next_handle);
        self.next_handle += 1;
        let mut pass = GpuPass::new(handle, hash, engine, is_optimization,
                                    should_optimize, sampler_count, now);
        if deferred {
            pass.async_pending = true;
            self.actions.push(Action::CompileAsync { pass: handle });
        }
        self.actions.push(Action::GeneratePass { hash, optimization: is_optimization });
        self.passes.insert(key, pass);
        handle
    }
    pub fn get(&mut self, engine: MaterialEngine, hash: u64,
               allow_deferred: bool, is_optimization: bool, now: f64)
               -> Option<PassHandle> {
        let pass = self.passes.get_mut(&(engine, is_optimization, hash))?;
        if !allow_deferred && pass.status == PassStatus::Queued {
            return None;
        }
        pass.refcount += 1;
        pass.gc_timestamp = now;
        Some(pass.handle)
    }
    fn find_mut(&mut self, handle: PassHandle) -> Option<&mut GpuPass> {
        self.passes.values_mut().find(|pass| pass.handle == handle)
    }
    fn find(&self, handle: PassHandle) -> Option<&GpuPass> {
        self.passes.values().find(|pass| pass.handle == handle)
    }
    pub fn status(&self, handle: PassHandle) -> Option<PassStatus> {
        self.find(handle).map(|pass| pass.status)
    }
    pub fn should_optimize(&self, handle: PassHandle) -> bool {
        self.find(handle).map(|pass| pass.should_optimize).unwrap_or(false)
    }
    pub fn shader_get(&self, handle: PassHandle) -> Option<ShaderHandle> {
        self.find(handle).and_then(|pass| pass.shader)
    }
    pub fn compilation_timestamp(&self, handle: PassHandle) -> u64 {
        self.find(handle).map(|pass| pass.compilation_timestamp).unwrap_or(0)
    }
    pub fn acquire(&mut self, handle: PassHandle, now: f64) {
        if let Some(pass) = self.find_mut(handle) {
            pass.refcount += 1;
            pass.gc_timestamp = now;
        }
    }
    pub fn release(&mut self, handle: PassHandle, now: f64) {
        if let Some(pass) = self.find_mut(handle) {
            pass.refcount -= 1;
            if pass.refcount <= 0 { pass.gc_timestamp = now; }
        }
    }
    fn finalize_compilation(&mut self, key: (MaterialEngine, bool, u64), now: f64) {
        let shader = ShaderHandle(self.next_shader);
        self.next_shader += 1;
        self.global_compilation_count += 1;
        let mut validation_error = None;
        if let Some(pass) = self.passes.get_mut(&key) {
            pass.async_pending = false;
            if validate_pass(pass.sampler_count, self.max_textures) {
                pass.shader = Some(shader);
                pass.status = PassStatus::Success;
            } else {
                pass.status = PassStatus::Failed;
                validation_error = Some((pass.sampler_count, self.max_textures));
            }
            pass.compilation_timestamp = self.global_compilation_count;
            let _ = now;
        }
        if let Some((samplers, limit)) = validation_error {
            self.actions.push(Action::ValidationError { samplers, limit });
        }
    }
    /// Poll async compilations, start queued ones whose delay elapsed, and
    /// garbage-collect orphaned passes.
    pub fn cache_update(&mut self, now: f64, async_ready: &[PassHandle]) {
        let keys: Vec<_> = self.passes.keys().copied().collect();
        for key in keys {
            let (handle, pending, ready, collectable, shader) = {
                let Some(pass) = self.passes.get(&key) else { continue };
                (pass.handle, pass.async_pending, pass.ready_to_compile(now),
                 pass.collectable(now), pass.shader)
            };
            if collectable {
                if pending {
                    self.actions.push(Action::CancelAsync { pass: handle });
                }
                if let Some(shader) = shader {
                    self.actions.push(Action::FreeShader(shader));
                }
                self.passes.remove(&key);
            } else if pending && async_ready.contains(&handle) {
                self.finalize_compilation(key, now);
            } else if ready {
                self.actions.push(Action::CompileSync { pass: handle });
                self.finalize_compilation(key, now);
            }
        }
    }
    pub fn ensure_ready(&mut self, handle: PassHandle, now: f64) {
        let key = self.passes.iter()
            .find(|(_, pass)| pass.handle == handle)
            .map(|(key, _)| *key);
        if let Some(key) = key {
            let queued = self.passes.get(&key)
                .map(|pass| pass.status == PassStatus::Queued)
                .unwrap_or(false);
            if queued {
                self.actions.push(Action::CompileSync { pass: handle });
                self.finalize_compilation(key, now);
            }
        }
    }
    pub fn cache_wait_for_all(&mut self, now: f64) {
        self.actions.push(Action::CompilerWaitAll);
        let keys: Vec<_> = self.passes.keys().copied().collect();
        for key in keys {
            let queued = self.passes.get(&key)
                .map(|pass| pass.status == PassStatus::Queued)
                .unwrap_or(false);
            if queued { self.finalize_compilation(key, now); }
        }
    }
    pub fn cache_free(&mut self) {
        self.actions.push(Action::CompilerPause);
        for pass in self.passes.values() {
            if pass.async_pending {
                self.actions.push(Action::CancelAsync { pass: pass.handle });
            }
            if let Some(shader) = pass.shader {
                self.actions.push(Action::FreeShader(shader));
            }
        }
        self.passes.clear();
        self.actions.push(Action::CompilerResume);
        self.initialized = false;
    }
    pub fn pass_count(&self) -> usize { self.passes.len() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn generate_compile_and_gc() {
        let mut cache = PassCache::new(16);
        cache.cache_init();
        let pass = cache.generate_pass(MaterialEngine::Eevee, 42, true, 4,
                                       false, false, 0.0);
        assert_eq!(cache.status(pass), Some(PassStatus::Queued));
        cache.cache_update(0.0, &[]);
        assert_eq!(cache.status(pass), Some(PassStatus::Success));
        assert!(cache.shader_get(pass).is_some());
        assert_eq!(cache.global_compilation_count, 1);
        // Same hash returns the same pass with another reference.
        let again = cache.generate_pass(MaterialEngine::Eevee, 42, true, 4,
                                        false, false, 1.0);
        assert_eq!(again, pass);
        cache.release(pass, 1.0);
        cache.release(pass, 1.0);
        cache.cache_update(1.0 + GC_DELAY_SECONDS, &[]);
        assert_eq!(cache.pass_count(), 0);
    }
    #[test]
    fn sampler_validation_and_optimization_delay() {
        let mut cache = PassCache::new(2);
        let bad = cache.generate_pass(MaterialEngine::Eevee, 1, false, 5,
                                      false, false, 0.0);
        cache.ensure_ready(bad, 0.0);
        assert_eq!(cache.status(bad), Some(PassStatus::Failed));
        let optimized = cache.generate_pass(MaterialEngine::Eevee, 2, false, 1,
                                            false, true, 0.0);
        cache.cache_update(1.0, &[]);
        assert_eq!(cache.status(optimized), Some(PassStatus::Queued));
        cache.cache_update(OPTIMIZATION_DELAY_SECONDS, &[]);
        assert_eq!(cache.status(optimized), Some(PassStatus::Success));
    }
}
