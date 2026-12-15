//! Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_query.mm` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal calls recorded as actions.
//! No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_query.mm";
pub const ORIGINAL_LINES: u32 = 129;
pub const STATUS: &str = "written";

//! Occlusion queries via Metal visibility-result buffers: begin/end set
//! the encoder visibility mode and offset; results are read back as u64
//! sample counts narrowed to u32. Native encoder calls are recorded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuQueryType { Occlusion, TimeElapsed }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MtlVisibilityResultMode { Disabled, Boolean, Counting }
pub const QUERIES_PER_BUFFER: u32 = 1024;

#[derive(Clone, Debug, PartialEq)]
pub enum MtlQueryAction {
    AllocateResultBuffer { buffer: u64, bytes: u64 },
    SetVisibilityMode { mode: MtlVisibilityResultMode, buffer: u64, offset: u64 },
    FreeResultBuffer { buffer: u64 },
}
pub fn to_mtl_type(t: GpuQueryType) -> MtlVisibilityResultMode {
    match t { GpuQueryType::Occlusion => MtlVisibilityResultMode::Counting,
              GpuQueryType::TimeElapsed => MtlVisibilityResultMode::Boolean }
}

#[derive(Clone, Debug)]
pub struct MtlQueryPool {
    pub query_issued: u32,
    pub query_type: GpuQueryType,
    pub initialized: bool,
    pub mtl_type: MtlVisibilityResultMode,
    pub buffers: Vec<u64>,
    pub results: Vec<u64>, // CPU mirror of visibility buffer contents
    pub in_query: bool,
    next_handle: u64,
    pub actions: Vec<MtlQueryAction>,
}
impl MtlQueryPool {
    pub fn new() -> Self { Self { query_issued: 0, query_type: GpuQueryType::Occlusion,
        initialized: false, mtl_type: MtlVisibilityResultMode::Disabled,
        buffers: Vec::new(), results: Vec::new(), in_query: false,
        next_handle: 1, actions: Vec::new() } }
    fn allocate(&mut self) {
        let buffer = self.next_handle; self.next_handle += 1;
        self.buffers.push(buffer);
        self.results.resize(self.buffers.len() * QUERIES_PER_BUFFER as usize, 0);
        self.actions.push(MtlQueryAction::AllocateResultBuffer {
            buffer, bytes: QUERIES_PER_BUFFER as u64 * 8 });
    }
    pub fn init(&mut self, query_type: GpuQueryType) {
        self.query_type = query_type;
        self.mtl_type = to_mtl_type(query_type);
        self.query_issued = 0; self.initialized = true; self.in_query = false;
        if self.buffers.is_empty() { self.allocate(); }
    }
    fn current_slot(&self) -> (u64, u64) {
        let idx = self.query_issued.saturating_sub(1);
        (self.buffers[(idx / QUERIES_PER_BUFFER) as usize],
         (idx % QUERIES_PER_BUFFER) as u64 * 8)
    }
    pub fn begin_query(&mut self) {
        if !self.initialized || self.in_query { return; }
        self.query_issued += 1;
        if (self.query_issued as usize) > self.buffers.len() * QUERIES_PER_BUFFER as usize {
            self.allocate();
        }
        let (buffer, offset) = self.current_slot();
        self.actions.push(MtlQueryAction::SetVisibilityMode {
            mode: self.mtl_type, buffer, offset });
        self.in_query = true;
    }
    pub fn end_query(&mut self) {
        if !self.in_query { return; }
        let (buffer, offset) = self.current_slot();
        self.actions.push(MtlQueryAction::SetVisibilityMode {
            mode: MtlVisibilityResultMode::Disabled, buffer, offset });
        self.in_query = false;
    }
    /// Test/device hook: deposit a sample count for a query slot.
    pub fn deposit_result(&mut self, query_index: u32, samples: u64) {
        if let Some(slot) = self.results.get_mut(query_index as usize) { *slot = samples; }
    }
    pub fn get_occlusion_result(&self, out: &mut [u32]) {
        for (i, dst) in out.iter_mut().enumerate() {
            *dst = self.results.get(i).map(|v| (*v).min(u32::MAX as u64) as u32).unwrap_or(0);
        }
    }
    pub fn free(&mut self) {
        for buffer in self.buffers.drain(..) {
            self.actions.push(MtlQueryAction::FreeResultBuffer { buffer });
        }
        self.results.clear(); self.initialized = false; self.query_issued = 0;
    }
}
impl Default for MtlQueryPool { fn default() -> Self { Self::new() } }
impl Drop for MtlQueryPool { fn drop(&mut self) { /* handles are stand-ins */ } }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn issue_and_read() {
        let mut q = MtlQueryPool::new();
        q.begin_query(); assert_eq!(q.query_issued, 0); // not initialized
        q.init(GpuQueryType::Occlusion);
        q.begin_query(); q.end_query(); q.begin_query(); q.end_query();
        assert_eq!(q.query_issued, 2);
        q.deposit_result(0, 123); q.deposit_result(1, u64::MAX);
        let mut out = [0u32; 3]; q.get_occlusion_result(&mut out);
        assert_eq!(out, [123, u32::MAX, 0]);
    }
    #[test] fn grows_past_one_buffer() {
        let mut q = MtlQueryPool::new(); q.init(GpuQueryType::Occlusion);
        for _ in 0..(QUERIES_PER_BUFFER + 1) { q.begin_query(); q.end_query(); }
        assert_eq!(q.buffers.len(), 2);
        q.free(); assert!(q.buffers.is_empty());
    }
}
