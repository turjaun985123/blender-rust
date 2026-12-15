//! Ray-tracing acceleration structures: top-level and bottom-level AS
//! allocation through the backend, gated on ray-query support, and
//! discard. Backend structures are stand-in handles recorded as actions.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_ray_tracing.cc";
pub const ORIGINAL_LINES: u32 = 39;
pub const STATUS: &str = "written-partial: backend acceleration-structure allocation is recorded as actions";

use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TopLevelAsHandle(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BottomLevelAsHandle(pub u64);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    TlasAlloc { name: String },
    BlasAlloc { name: String },
    TlasDiscard(TopLevelAsHandle),
    BlasDiscard(BottomLevelAsHandle),
}

#[derive(Debug, Default)]
pub struct RayTracingBackend {
    pub ray_query_support: bool,
    tlas: HashMap<TopLevelAsHandle, String>,
    blas: HashMap<BottomLevelAsHandle, String>,
    next: u64,
    pub actions: Vec<Action>,
}
impl RayTracingBackend {
    pub fn new(ray_query_support: bool) -> Self {
        Self { ray_query_support, next: 1, ..Default::default() }
    }
    pub fn tlas_alloc(&mut self, name: &str) -> Option<TopLevelAsHandle> {
        if !self.ray_query_support { return None; }
        let handle = TopLevelAsHandle(self.next);
        self.next += 1;
        self.tlas.insert(handle, name.into());
        self.actions.push(Action::TlasAlloc { name: name.into() });
        Some(handle)
    }
    pub fn blas_alloc(&mut self, name: &str) -> Option<BottomLevelAsHandle> {
        if !self.ray_query_support { return None; }
        let handle = BottomLevelAsHandle(self.next);
        self.next += 1;
        self.blas.insert(handle, name.into());
        self.actions.push(Action::BlasAlloc { name: name.into() });
        Some(handle)
    }
    pub fn tlas_discard(&mut self, handle: TopLevelAsHandle) -> bool {
        if self.tlas.remove(&handle).is_some() {
            self.actions.push(Action::TlasDiscard(handle));
            true
        } else { false }
    }
    pub fn blas_discard(&mut self, handle: BottomLevelAsHandle) -> bool {
        if self.blas.remove(&handle).is_some() {
            self.actions.push(Action::BlasDiscard(handle));
            true
        } else { false }
    }
    pub fn live_counts(&self) -> (usize, usize) { (self.tlas.len(), self.blas.len()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn allocation_gated_on_support() {
        let mut unsupported = RayTracingBackend::new(false);
        assert!(unsupported.tlas_alloc("scene").is_none());
        let mut backend = RayTracingBackend::new(true);
        let tlas = backend.tlas_alloc("scene").unwrap();
        let blas = backend.blas_alloc("mesh").unwrap();
        assert_eq!(backend.live_counts(), (1, 1));
        assert!(backend.tlas_discard(tlas));
        assert!(backend.blas_discard(blas));
        assert!(!backend.tlas_discard(tlas));
        assert_eq!(backend.live_counts(), (0, 0));
    }
}
