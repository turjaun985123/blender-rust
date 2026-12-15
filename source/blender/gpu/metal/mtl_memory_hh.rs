// Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_memory.hh` (commit 7d892b4e).
// Backend logic over stand-in handles; native Metal calls recorded as actions.
// No verbatim upstream code.
// #![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_memory.hh";
pub const ORIGINAL_LINES: u32 = 543;
pub const STATUS: &str = "written-partial: native MTLBuffer/device allocation recorded as actions; pool, circular and safe-free logic mirrored on CPU";

// Metal memory management declaration: buffers, ranges, circular
// (scratch) buffers, the size-ordered buffer pool, safe-free lists that
// defer reuse until GPU work completes, and the scratch manager.
use std::collections::{BTreeMap, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};

pub const MTL_NUM_SAFE_FRAMES: usize = 3;
pub type MtlResourceOptions = u64;
pub mod resource_options {
    pub const STORAGE_SHARED: u64 = 0;
    pub const STORAGE_MANAGED: u64 = 1 << 4;
    pub const STORAGE_PRIVATE: u64 = 2 << 4;
    pub const CPU_CACHE_WRITE_COMBINED: u64 = 1 << 0;
    pub fn storage_mode(o: u64) -> u64 { o & (3 << 4) }
    pub fn is_cpu_visible(o: u64) -> bool { storage_mode(o) != STORAGE_PRIVATE }
}
#[derive(Clone, Debug, PartialEq)]
pub enum MtlMemoryAction {
    CreateBuffer { handle: u64, size: u64, options: u64 },
    ReleaseBuffer { handle: u64 },
    FlushRange { handle: u64, offset: u64, length: u64 },
    SetLabel { handle: u64, label: String },
}

#[derive(Debug)]
pub struct MtlBuffer {
    pub metal_buffer: u64, pub data: Vec<u8>, pub is_external: bool,
    pub options: MtlResourceOptions, pub device: u64,
    pub alignment: u64, pub size: u64, pub usage_size: u64,
    pub in_use: AtomicBool, pub label: String,
    pub actions: Vec<MtlMemoryAction>,
}
// Atomics are not Clone: clone a snapshot of the current value into a
// fresh, independent atomic (same Relaxed ordering as flag/get_in_use).
impl Clone for MtlBuffer {
    fn clone(&self) -> Self {
        Self { metal_buffer: self.metal_buffer, data: self.data.clone(),
            is_external: self.is_external, options: self.options,
            device: self.device, alignment: self.alignment, size: self.size,
            usage_size: self.usage_size,
            in_use: AtomicBool::new(self.in_use.load(Ordering::Relaxed)),
            label: self.label.clone(), actions: self.actions.clone() }
    }
}
impl MtlBuffer {
    pub fn new(device: u64, handle: u64, size: u64, options: u64, alignment: u64) -> Self {
        let aligned = size.div_ceil(alignment.max(1)) * alignment.max(1);
        Self { metal_buffer: handle, data: vec![0; aligned as usize],
            is_external: false, options, device, alignment: alignment.max(1),
            size: aligned, usage_size: size, in_use: AtomicBool::new(false),
            label: String::new(),
            actions: vec![MtlMemoryAction::CreateBuffer { handle, size: aligned, options }] }
    }
    pub fn external(handle: u64, size: u64) -> Self {
        Self { metal_buffer: handle, data: Vec::new(), is_external: true, options: 0,
            device: 0, alignment: 1, size, usage_size: size,
            in_use: AtomicBool::new(false), label: String::new(), actions: Vec::new() }
    }
    pub fn get_metal_buffer(&self) -> u64 { self.metal_buffer }
    pub fn get_host_ptr(&mut self) -> Option<&mut [u8]> {
        if self.is_external || !resource_options::is_cpu_visible(self.options) { None }
        else { Some(&mut self.data) }
    }
    pub fn get_size(&self) -> u64 { self.size }
    pub fn get_size_used(&self) -> u64 { self.usage_size }
    pub fn set_usage_size(&mut self, s: u64) { self.usage_size = s.min(self.size); }
    pub fn requires_flush(&self) -> bool {
        resource_options::storage_mode(self.options) == resource_options::STORAGE_MANAGED }
    pub fn flush(&mut self) { self.flush_range(0, self.usage_size); }
    pub fn flush_range(&mut self, offset: u64, length: u64) {
        if self.requires_flush() {
            self.actions.push(MtlMemoryAction::FlushRange {
                handle: self.metal_buffer, offset, length });
        }
    }
    pub fn flag_in_use(&self, used: bool) { self.in_use.store(used, Ordering::Relaxed); }
    pub fn get_in_use(&self) -> bool { self.in_use.load(Ordering::Relaxed) }
    pub fn set_label(&mut self, label: &str) {
        self.label = label.into();
        self.actions.push(MtlMemoryAction::SetLabel {
            handle: self.metal_buffer, label: label.into() });
    }
    pub fn get_resource_options(&self) -> u64 { self.options }
    pub fn get_alignment(&self) -> u64 { self.alignment }
    pub fn free(&mut self) {
        if self.metal_buffer != 0 {
            self.actions.push(MtlMemoryAction::ReleaseBuffer { handle: self.metal_buffer });
            self.metal_buffer = 0; self.data.clear();
        }
    }
    pub fn debug_ensure_used(&self) -> bool { self.get_in_use() }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MtlBufferRange { pub metal_buffer: u64, pub buffer_offset: u64,
    pub size: u64, pub options: MtlResourceOptions }
impl MtlBufferRange {
    pub fn requires_flush(&self) -> bool {
        resource_options::storage_mode(self.options) == resource_options::STORAGE_MANAGED }
    pub fn flush(&self) -> Option<MtlMemoryAction> {
        self.requires_flush().then_some(MtlMemoryAction::FlushRange {
            handle: self.metal_buffer, offset: self.buffer_offset, length: self.size })
    }
    pub fn is_valid(&self) -> bool { self.metal_buffer != 0 && self.size > 0 }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MtlTemporaryBuffer { pub buffer: u64, pub offset: u64, pub size: u64,
    pub range: MtlBufferRange }

/// Bump allocator over one large buffer, reset per frame; grows (by
/// reallocating) when allowed and an allocation does not fit.
#[derive(Clone, Debug)]
pub struct MtlCircularBuffer {
    pub context: u64, pub ssbo_source: u64,
    pub buffer: u64, pub capacity: u64, pub current_offset: u64,
    pub can_resize: bool, pub used_frame_index: u64, pub last_flush_base_offset: u64,
    pub data: Vec<u8>, pub actions: Vec<MtlMemoryAction>, next_handle: u64,
}
impl MtlCircularBuffer {
    pub fn new(context: u64, initial_size: u64, allow_grow: bool) -> Self { Self {
        context, ssbo_source: 0, buffer: 1, capacity: initial_size, current_offset: 0,
        can_resize: allow_grow, used_frame_index: 0, last_flush_base_offset: 0,
        data: vec![0; initial_size as usize], actions: Vec::new(), next_handle: 2 } }
    pub fn allocate_range(&mut self, size: u64) -> MtlTemporaryBuffer {
        self.allocate_range_aligned(size, 1) }
    pub fn allocate_range_aligned(&mut self, size: u64, alignment: u64)
        -> MtlTemporaryBuffer {
        let align = alignment.max(1);
        let mut offset = self.current_offset.div_ceil(align) * align;
        if offset + size > self.capacity {
            if self.can_resize {
                let new_cap = (offset + size).next_power_of_two();
                self.actions.push(MtlMemoryAction::ReleaseBuffer { handle: self.buffer });
                self.buffer = self.next_handle; self.next_handle += 1;
                self.capacity = new_cap; self.data.resize(new_cap as usize, 0);
                self.actions.push(MtlMemoryAction::CreateBuffer {
                    handle: self.buffer, size: new_cap, options: 0 });
            } else { offset = 0; } // wrap; caller guarantees frame safety
            if offset + size > self.capacity { return MtlTemporaryBuffer::default(); }
        }
        self.current_offset = offset + size;
        MtlTemporaryBuffer { buffer: self.buffer, offset, size,
            range: MtlBufferRange { metal_buffer: self.buffer, buffer_offset: offset,
                size, options: resource_options::STORAGE_SHARED } }
    }
    pub fn flush(&mut self) {
        if self.current_offset > self.last_flush_base_offset {
            self.actions.push(MtlMemoryAction::FlushRange { handle: self.buffer,
                offset: self.last_flush_base_offset,
                length: self.current_offset - self.last_flush_base_offset });
            self.last_flush_base_offset = self.current_offset;
        }
    }
    pub fn reset(&mut self) {
        self.current_offset = 0; self.last_flush_base_offset = 0;
        self.used_frame_index += 1;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MtlBufferHandle { pub buffer: u64, pub buffer_size: u64, pub insert_time: i64 }
impl MtlBufferHandle {
    pub fn from_buffer(b: &MtlBuffer, now: i64) -> Self {
        Self { buffer: b.metal_buffer, buffer_size: b.size, insert_time: now } }
    pub fn compare_size(size: u64) -> Self {
        Self { buffer: 0, buffer_size: size, insert_time: 0 } }
}
/// Ordering for the pool multiset: by size, then insertion time, then id.
pub fn compare_mtl_buffer(a: &MtlBufferHandle, b: &MtlBufferHandle)
    -> std::cmp::Ordering {
    a.buffer_size.cmp(&b.buffer_size)
        .then(a.insert_time.cmp(&b.insert_time)).then(a.buffer.cmp(&b.buffer))
}

/// Buffers freed while GPU work may still reference them; flushed in bulk
/// once the owning workload completes or thresholds are crossed.
#[derive(Debug, Default)]
pub struct MtlSafeFreeList {
    pub buffers: Vec<u64>, pub freed_size: AtomicU64,
    pub reference_count: i32, pub in_free_queue: bool,
    pub referenced_by_workload: bool, pub current_list_index: usize,
}
impl Clone for MtlSafeFreeList {
    fn clone(&self) -> Self {
        Self { buffers: self.buffers.clone(),
            freed_size: AtomicU64::new(self.freed_size.load(Ordering::Relaxed)),
            reference_count: self.reference_count,
            in_free_queue: self.in_free_queue,
            referenced_by_workload: self.referenced_by_workload,
            current_list_index: self.current_list_index }
    }
}
impl MtlSafeFreeList {
    pub const MAX_NUM_BUFFERS: usize = 8192;
    pub const MIN_BUFFER_FLUSH_COUNT: usize = 120;
    pub const MIN_FLUSH_SIZE: u64 = 256 * 1024 * 1024;
    pub fn new() -> Self { Self::default() }
    pub fn insert_buffer(&mut self, buffer: u64, size: u64) {
        self.buffers.push(buffer);
        self.freed_size.fetch_add(size, Ordering::Relaxed);
        self.current_list_index = self.buffers.len();
    }
    pub fn should_flush(&self) -> bool {
        self.buffers.len() >= Self::MIN_BUFFER_FLUSH_COUNT
            || self.freed_size.load(Ordering::Relaxed) >= Self::MIN_FLUSH_SIZE
            || self.buffers.len() >= Self::MAX_NUM_BUFFERS
    }
    pub fn increment_reference(&mut self) { self.reference_count += 1; }
    pub fn decrement_reference(&mut self) { self.reference_count -= 1; }
    pub fn flag_in_queue(&mut self) { self.in_free_queue = true; }
    pub fn is_releasable(&self) -> bool {
        self.reference_count <= 0 && !self.referenced_by_workload }
    pub fn drain(&mut self) -> Vec<u64> {
        self.freed_size.store(0, Ordering::Relaxed);
        self.current_list_index = 0;
        std::mem::take(&mut self.buffers)
    }
}

#[derive(Debug, Default)]
pub struct MtlBufferPool {
    pub initialized: bool, pub device: u64,
    pub pools: BTreeMap<u64, Vec<MtlBufferHandle>>, // options -> size-ordered
    pub allocations: Vec<u64>,
    pub completed_safelist_queue: VecDeque<MtlSafeFreeList>,
    pub current_free_list: MtlSafeFreeList,
    pub allocations_in_pool: AtomicI64,
    pub total_allocation_bytes: AtomicI64,
    pub per_frame_allocation_count: AtomicI64,
    pub buffers_in_pool: AtomicI64,
}
impl Clone for MtlBufferPool {
    fn clone(&self) -> Self {
        Self { initialized: self.initialized, device: self.device,
            pools: self.pools.clone(), allocations: self.allocations.clone(),
            completed_safelist_queue: self.completed_safelist_queue.clone(),
            current_free_list: self.current_free_list.clone(),
            allocations_in_pool: AtomicI64::new(
                self.allocations_in_pool.load(Ordering::Relaxed)),
            total_allocation_bytes: AtomicI64::new(
                self.total_allocation_bytes.load(Ordering::Relaxed)),
            per_frame_allocation_count: AtomicI64::new(
                self.per_frame_allocation_count.load(Ordering::Relaxed)),
            buffers_in_pool: AtomicI64::new(
                self.buffers_in_pool.load(Ordering::Relaxed)) }
    }
}
impl MtlBufferPool {
    pub const SIZE_THRESHOLD_FACTOR: f64 = 1.26;
    pub fn new() -> Self { Self::default() }
    pub fn ensure_buffer_pool(&mut self, options: u64) {
        self.pools.entry(options).or_default(); }
    pub fn insert_buffer_into_pool(&mut self, options: u64, handle: MtlBufferHandle) {
        let list = self.pools.entry(options).or_default();
        let pos = list.binary_search_by(|h| compare_mtl_buffer(h, &handle))
            .unwrap_or_else(|e| e);
        list.insert(pos, handle);
        self.buffers_in_pool.fetch_add(1, Ordering::Relaxed);
        self.allocations_in_pool.fetch_add(handle.buffer_size as i64, Ordering::Relaxed);
    }
    /// Best fit: smallest pooled buffer within the threshold factor.
    pub fn take_from_pool(&mut self, options: u64, size: u64) -> Option<MtlBufferHandle> {
        let list = self.pools.get_mut(&options)?;
        let pos = list.iter().position(|h| h.buffer_size >= size)?;
        if (list[pos].buffer_size as f64) > size as f64 * Self::SIZE_THRESHOLD_FACTOR {
            return None;
        }
        let handle = list.remove(pos);
        self.buffers_in_pool.fetch_sub(1, Ordering::Relaxed);
        self.allocations_in_pool.fetch_sub(handle.buffer_size as i64, Ordering::Relaxed);
        Some(handle)
    }
    pub fn allocations_list_insert(&mut self, buffer: u64) { self.allocations.push(buffer); }
    pub fn allocations_list_delete(&mut self, buffer: u64) {
        self.allocations.retain(|b| *b != buffer); }
    pub fn allocations_list_delete_all(&mut self) -> Vec<u64> {
        std::mem::take(&mut self.allocations) }
    pub fn has_completed_safe_lists(&self) -> bool {
        !self.completed_safelist_queue.is_empty() }
    pub fn get_current_safe_list(&mut self) -> &mut MtlSafeFreeList {
        &mut self.current_free_list }
    pub fn push_completed_safe_list(&mut self, list: MtlSafeFreeList) {
        self.completed_safelist_queue.push_back(list); }
    pub fn begin_new_safe_list(&mut self, only_if_should_flush: bool) {
        if only_if_should_flush && !self.current_free_list.should_flush() { return; }
        let old = std::mem::take(&mut self.current_free_list);
        if !old.buffers.is_empty() { self.push_completed_safe_list(old); }
    }
}

#[derive(Clone, Debug)]
pub struct MtlScratchBufferManager {
    pub context: u64, pub initialised: bool, pub current_scratch_buffer: usize,
    pub scratch_buffers: Vec<MtlCircularBuffer>, pub bound_ssbo_slot: Option<i32>,
}
impl MtlScratchBufferManager {
    pub const MAX_SCRATCH_BUFFERS: usize = MTL_NUM_SAFE_FRAMES;
    pub const SCRATCH_BUFFER_MAX_SIZE: u64 = 128 * 1024 * 1024;
    pub const SCRATCH_BUFFER_INITIAL_SIZE: u64 = 16 * 1024 * 1024;
    pub fn new(context: u64) -> Self { Self { context, initialised: false,
        current_scratch_buffer: 0, scratch_buffers: Vec::new(), bound_ssbo_slot: None } }
    pub fn init(&mut self) {
        if self.initialised { return; }
        self.scratch_buffers = (0..Self::MAX_SCRATCH_BUFFERS)
            .map(|_| MtlCircularBuffer::new(self.context,
                Self::SCRATCH_BUFFER_INITIAL_SIZE, true)).collect();
        self.initialised = true;
    }
    pub fn free(&mut self) { self.scratch_buffers.clear(); self.initialised = false; }
    pub fn scratch_buffer_allocate_range(&mut self, size: u64) -> MtlTemporaryBuffer {
        self.scratch_buffer_allocate_range_aligned(size, 1) }
    pub fn scratch_buffer_allocate_range_aligned(&mut self, size: u64, alignment: u64)
        -> MtlTemporaryBuffer {
        if !self.initialised || size > Self::SCRATCH_BUFFER_MAX_SIZE {
            return MtlTemporaryBuffer::default(); }
        let idx = self.current_scratch_buffer;
        self.scratch_buffers[idx].allocate_range_aligned(size, alignment)
    }
    pub fn ensure_increment_scratch_buffer(&mut self) {
        if self.scratch_buffers.is_empty() { return; }
        self.current_scratch_buffer =
            (self.current_scratch_buffer + 1) % self.scratch_buffers.len();
        let idx = self.current_scratch_buffer;
        self.scratch_buffers[idx].reset();
    }
    pub fn flush_active_scratch_buffer(&mut self) {
        if let Some(b) = self.scratch_buffers.get_mut(self.current_scratch_buffer) {
            b.flush(); }
    }
    pub fn bind_as_ssbo(&mut self, slot: i32) { self.bound_ssbo_slot = Some(slot); }
    pub fn unbind_as_ssbo(&mut self) { self.bound_ssbo_slot = None; }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn buffer_alignment_and_flush() {
        let mut b = MtlBuffer::new(1, 7, 100, resource_options::STORAGE_MANAGED, 64);
        assert_eq!(b.get_size(), 128); assert!(b.requires_flush());
        b.flush(); assert_eq!(b.actions.len(), 2);
        let mut p = MtlBuffer::new(1, 8, 16, resource_options::STORAGE_PRIVATE, 1);
        assert!(p.get_host_ptr().is_none()); assert!(!p.requires_flush());
    }
    #[test] fn circular_grows_and_resets() {
        let mut c = MtlCircularBuffer::new(1, 64, true);
        assert_eq!(c.allocate_range_aligned(10, 16).offset, 0);
        assert_eq!(c.allocate_range_aligned(10, 16).offset, 16);
        let big = c.allocate_range(256); assert!(big.size == 256 && c.capacity >= 256);
        c.flush(); c.reset(); assert_eq!(c.current_offset, 0);
    }
    #[test] fn pool_best_fit_within_threshold() {
        let mut pool = MtlBufferPool::new();
        pool.insert_buffer_into_pool(0, MtlBufferHandle { buffer: 1, buffer_size: 1000, insert_time: 0 });
        pool.insert_buffer_into_pool(0, MtlBufferHandle { buffer: 2, buffer_size: 200, insert_time: 0 });
        assert_eq!(pool.take_from_pool(0, 180).map(|h| h.buffer), Some(2));
        assert!(pool.take_from_pool(0, 100).is_none()); // 1000 > 100*1.26
        let mut list = MtlSafeFreeList::new();
        for i in 0..MtlSafeFreeList::MIN_BUFFER_FLUSH_COUNT { list.insert_buffer(i as u64, 8); }
        assert!(list.should_flush());
    }
}
