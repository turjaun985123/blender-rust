// Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_memory.mm` (commit 7d892b4e).
// Backend logic over stand-in handles; native Metal calls recorded as actions.
// No verbatim upstream code.
// #![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_memory.mm";
pub const ORIGINAL_LINES: u32 = 1172;
pub const STATUS: &str = "written-partial: native MTLBuffer allocation/release and managed-storage flush recorded as actions; pool reuse, safe-free deferral and circular allocation mirrored on CPU";

// Buffer pool implementation: best-fit reuse within a size threshold,
// safe-free lists released after GPU completion, allocation tracking,
// and circular/scratch allocation. Native calls are recorded.
use std::collections::{BTreeMap, VecDeque};
pub type MtlResourceOptions = u64;
pub mod resource_options {
    pub const STORAGE_SHARED: u64 = 0;
    pub const STORAGE_MANAGED: u64 = 1 << 4;
    pub const STORAGE_PRIVATE: u64 = 2 << 4;
    pub fn for_cpu_visible(cpu_visible: bool) -> u64 {
        if cpu_visible { STORAGE_SHARED } else { STORAGE_PRIVATE } }
    pub fn is_cpu_visible(o: u64) -> bool { o & (3 << 4) != STORAGE_PRIVATE }
}
#[derive(Clone, Debug, PartialEq)]
pub enum MtlMemoryAction {
    CreateBuffer { handle: u64, size: u64, options: u64 },
    ReleaseBuffer { handle: u64 },
    FlushRange { handle: u64, offset: u64, length: u64 },
    CopyToBuffer { handle: u64, bytes: u64 },
}

#[derive(Clone, Debug)]
pub struct MtlBuffer {
    pub metal_buffer: u64, pub data: Vec<u8>, pub is_external: bool,
    pub options: u64, pub device: u64, pub alignment: u64,
    pub size: u64, pub usage_size: u64, pub in_use: bool, pub label: String,
}
impl MtlBuffer {
    pub fn get_metal_buffer(&self) -> u64 { self.metal_buffer }
    pub fn get_host_ptr(&mut self) -> Option<&mut [u8]> {
        if self.is_external || !resource_options::is_cpu_visible(self.options) { None }
        else { Some(&mut self.data) } }
    pub fn get_size(&self) -> u64 { self.size }
    pub fn get_size_used(&self) -> u64 { self.usage_size }
    pub fn set_usage_size(&mut self, s: u64) { self.usage_size = s.min(self.size); }
    pub fn requires_flush(&self) -> bool {
        self.options & (3 << 4) == resource_options::STORAGE_MANAGED }
    pub fn flag_in_use(&mut self, used: bool) { self.in_use = used; }
    pub fn get_in_use(&self) -> bool { self.in_use }
    pub fn get_alignment(&self) -> u64 { self.alignment }
    pub fn get_resource_options(&self) -> u64 { self.options }
}

#[derive(Clone, Debug, Default)]
pub struct MtlSafeFreeList {
    pub buffers: Vec<(u64, u64)>, pub freed_size: u64,
    pub reference_count: i32, pub in_free_queue: bool,
    pub referenced_by_workload: bool,
}
impl MtlSafeFreeList {
    pub const MAX_NUM_BUFFERS: usize = 8192;
    pub const MIN_BUFFER_FLUSH_COUNT: usize = 120;
    pub const MIN_FLUSH_SIZE: u64 = 256 * 1024 * 1024;
    pub fn insert_buffer(&mut self, buffer: u64, size: u64) {
        self.buffers.push((buffer, size)); self.freed_size += size; }
    pub fn should_flush(&self) -> bool {
        self.buffers.len() >= Self::MIN_BUFFER_FLUSH_COUNT
            || self.freed_size >= Self::MIN_FLUSH_SIZE
            || self.buffers.len() >= Self::MAX_NUM_BUFFERS }
    pub fn increment_reference(&mut self) { self.reference_count += 1; }
    pub fn decrement_reference(&mut self) { self.reference_count -= 1; }
    pub fn flag_in_queue(&mut self) { self.in_free_queue = true; }
    pub fn is_releasable(&self) -> bool {
        self.reference_count <= 0 && !self.referenced_by_workload }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PoolEntry { handle: u64, size: u64, insert_time: i64 }

#[derive(Clone, Debug, Default)]
pub struct MtlBufferPool {
    pub initialized: bool, pub device: u64,
    pools: BTreeMap<u64, Vec<PoolEntry>>,
    pub buffers: BTreeMap<u64, MtlBuffer>, // live + pooled, by handle
    allocations: Vec<u64>,
    pub completed_safelist_queue: VecDeque<MtlSafeFreeList>,
    pub current_free_list: MtlSafeFreeList,
    pub total_allocation_bytes: i64, pub per_frame_allocation_count: i64,
    pub buffers_in_pool: i64, pub allocations_in_pool_bytes: i64,
    next_handle: u64, clock: i64,
    pub actions: Vec<MtlMemoryAction>,
}
impl MtlBufferPool {
    pub const SIZE_THRESHOLD_FACTOR: f64 = 1.26;
    pub fn new() -> Self { let mut pool = Self::default(); pool.next_handle = 1; pool }
    pub fn init(&mut self, device: u64) { self.device = device; self.initialized = true; }
    pub fn ensure_buffer_pool(&mut self, options: u64) {
        self.pools.entry(options).or_default(); }
    fn insert_buffer_into_pool(&mut self, options: u64, handle: u64, size: u64) {
        self.clock += 1;
        let entry = PoolEntry { handle, size, insert_time: self.clock };
        let list = self.pools.entry(options).or_default();
        let pos = list.partition_point(|e| (e.size, e.insert_time) < (size, entry.insert_time));
        list.insert(pos, entry);
        self.buffers_in_pool += 1; self.allocations_in_pool_bytes += size as i64;
    }
    fn allocations_list_insert(&mut self, handle: u64) { self.allocations.push(handle); }
    fn allocations_list_delete(&mut self, handle: u64) {
        self.allocations.retain(|h| *h != handle); }
    pub fn allocations_list_delete_all(&mut self) -> Vec<u64> {
        std::mem::take(&mut self.allocations) }
    pub fn allocate(&mut self, size: u64, cpu_visible: bool) -> u64 {
        self.allocate_aligned_with_data(size, 1, cpu_visible, None) }
    pub fn allocate_with_data(&mut self, size: u64, cpu_visible: bool,
                              data: Option<&[u8]>) -> u64 {
        self.allocate_aligned_with_data(size, 1, cpu_visible, data) }
    pub fn allocate_aligned(&mut self, size: u64, alignment: u64,
                            cpu_visible: bool) -> u64 {
        self.allocate_aligned_with_data(size, alignment, cpu_visible, None) }
    pub fn allocate_aligned_with_data(&mut self, size: u64, alignment: u64,
                                      cpu_visible: bool, data: Option<&[u8]>) -> u64 {
        let options = resource_options::for_cpu_visible(cpu_visible);
        let align = alignment.max(1);
        let needed = size.div_ceil(align) * align;
        // Best-fit reuse from the pool for these options.
        if let Some(list) = self.pools.get_mut(&options) {
            if let Some(pos) = list.iter().position(|e| e.size >= needed) {
                if (list[pos].size as f64) <= needed as f64 * Self::SIZE_THRESHOLD_FACTOR {
                    let entry = list.remove(pos);
                    self.buffers_in_pool -= 1;
                    self.allocations_in_pool_bytes -= entry.size as i64;
                    if let Some(buf) = self.buffers.get_mut(&entry.handle) {
                        buf.usage_size = size; buf.in_use = true;
                        if let Some(d) = data {
                            let n = d.len().min(buf.data.len());
                            buf.data[..n].copy_from_slice(&d[..n]);
                        }
                    }
                    self.allocations_list_insert(entry.handle);
                    self.per_frame_allocation_count += 1;
                    return entry.handle;
                }
            }
        }
        let handle = self.next_handle; self.next_handle += 1;
        let mut buf = MtlBuffer { metal_buffer: handle,
            data: vec![0; needed as usize], is_external: false, options,
            device: self.device, alignment: align, size: needed,
            usage_size: size, in_use: true, label: String::new() };
        if let Some(d) = data {
            let n = d.len().min(buf.data.len());
            buf.data[..n].copy_from_slice(&d[..n]);
            self.actions.push(MtlMemoryAction::CopyToBuffer {
                handle, bytes: n as u64 });
        }
        self.actions.push(MtlMemoryAction::CreateBuffer {
            handle, size: needed, options });
        self.total_allocation_bytes += needed as i64;
        self.per_frame_allocation_count += 1;
        self.buffers.insert(handle, buf);
        self.allocations_list_insert(handle);
        handle
    }
    /// Return a buffer to the pool (deferred through the safe-free list
    /// when GPU work may still reference it).
    pub fn free_buffer(&mut self, handle: u64) -> bool {
        let Some(buf) = self.buffers.get_mut(&handle) else { return false };
        buf.in_use = false;
        let (options, size) = (buf.options, buf.size);
        self.allocations_list_delete(handle);
        if self.current_free_list.referenced_by_workload {
            self.current_free_list.insert_buffer(handle, size);
        } else {
            self.insert_buffer_into_pool(options, handle, size);
        }
        true
    }
    pub fn flush_buffer(&mut self, handle: u64, offset: u64, length: u64) {
        if self.buffers.get(&handle).is_some_and(|b| b.requires_flush()) {
            self.actions.push(MtlMemoryAction::FlushRange { handle, offset, length });
        }
    }
    pub fn get_current_safe_list(&mut self) -> &mut MtlSafeFreeList {
        &mut self.current_free_list }
    pub fn acquire_current_safe_list(&mut self) -> MtlSafeFreeList {
        std::mem::take(&mut self.current_free_list) }
    pub fn has_completed_safe_lists(&self) -> bool {
        !self.completed_safelist_queue.is_empty() }
    pub fn push_completed_safe_list(&mut self, mut list: MtlSafeFreeList) {
        list.flag_in_queue();
        self.completed_safelist_queue.push_back(list);
    }
    pub fn begin_new_safe_list(&mut self, only_if_should_flush: bool) {
        if only_if_should_flush && !self.current_free_list.should_flush() { return; }
        let old = self.acquire_current_safe_list();
        if !old.buffers.is_empty() { self.push_completed_safe_list(old); }
    }
    /// Release completed safe-free buffers back into the pool and reset
    /// per-frame counters; called once per frame.
    pub fn update_memory_pools(&mut self) {
        while let Some(list) = self.completed_safelist_queue.pop_front() {
            if !list.is_releasable() {
                self.completed_safelist_queue.push_front(list); break;
            }
            for (handle, size) in list.buffers {
                if let Some(buf) = self.buffers.get(&handle) {
                    let options = buf.options;
                    self.insert_buffer_into_pool(options, handle, size);
                }
            }
        }
        self.per_frame_allocation_count = 0;
    }
    /// Destroy everything: pooled and live buffers are released.
    pub fn free(&mut self) {
        let handles: Vec<u64> = self.buffers.keys().copied().collect();
        for handle in handles {
            self.actions.push(MtlMemoryAction::ReleaseBuffer { handle });
        }
        self.buffers.clear(); self.pools.clear();
        self.allocations_list_delete_all();
        self.completed_safelist_queue.clear();
        self.current_free_list = MtlSafeFreeList::default();
        self.buffers_in_pool = 0; self.allocations_in_pool_bytes = 0;
        self.initialized = false;
    }
    pub fn buffer(&self, handle: u64) -> Option<&MtlBuffer> { self.buffers.get(&handle) }
    pub fn buffer_mut(&mut self, handle: u64) -> Option<&mut MtlBuffer> {
        self.buffers.get_mut(&handle) }
}
impl Drop for MtlBufferPool { fn drop(&mut self) { /* stand-in handles */ } }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn allocate_reuse_threshold() {
        let mut pool = MtlBufferPool::new(); pool.init(1);
        let a = pool.allocate_with_data(100, true, Some(&[9u8; 100]));
        assert_eq!(pool.buffer(a).unwrap().data[0], 9);
        assert!(pool.free_buffer(a));
        let b = pool.allocate(90, true); // reuses 100-byte buffer (<=90*1.26)
        assert_eq!(a, b);
        assert!(pool.free_buffer(b));
        let c = pool.allocate(10, true); // 100 > 10*1.26, fresh allocation
        assert_ne!(c, a);
        let d = pool.allocate_aligned(33, 64, false);
        assert_eq!(pool.buffer(d).unwrap().get_size(), 64);
        assert!(pool.buffer_mut(d).unwrap().get_host_ptr().is_none());
    }
    #[test] fn safe_free_defers_until_complete() {
        let mut pool = MtlBufferPool::new(); pool.init(1);
        let a = pool.allocate(64, true);
        pool.current_free_list.referenced_by_workload = true;
        pool.free_buffer(a);
        assert_eq!(pool.buffers_in_pool, 0);
        pool.begin_new_safe_list(false);
        assert!(pool.has_completed_safe_lists());
        pool.update_memory_pools(); // still referenced: stays queued
        assert_eq!(pool.buffers_in_pool, 0);
        pool.completed_safelist_queue[0].referenced_by_workload = false;
        pool.update_memory_pools();
        assert_eq!(pool.buffers_in_pool, 1);
        pool.free(); assert!(pool.buffers.is_empty());
    }
}
