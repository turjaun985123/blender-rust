//! Port of upstream Blender file `intern/guardedalloc/intern/memory_usage.cc`.
//!
//! Per-thread memory counters with a global registry: each thread owns a
//! cache-line-aligned `Local` (bytes/blocks, possibly negative when another
//! thread frees its allocations); totals sum all locals plus the "outside
//! locals" counters that absorb a thread's counts when it exits. Peak usage
//! is updated lazily, only after a thread allocates past a 1 MiB threshold
//! since the last peak update. Once the main thread's local is destructed,
//! counting switches to the global counters so leak detection at exit stays
//! correct.
//!
//! Stand-in note: thread-locals are modelled by a registry keyed by thread
//! id, and local destruction is an explicit `unregister_local` call, because
//! real TLS destruction ordering at process exit is not ported.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::ThreadId;

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/guardedalloc/intern/memory_usage.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 282;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: real thread_local storage and its exit-time destruction ordering";

/// Bytes a thread must allocate since the last peak update before the peak
/// is recomputed (`peak_update_threshold`). Peak can therefore under-report
/// by up to this much per thread; large allocations always trigger it.
pub const PEAK_UPDATE_THRESHOLD: i64 = 1024 * 1024;

/// Per-thread counters, aligned to a cache line to avoid false sharing.
#[repr(align(128))]
pub struct Local {
    /// Shared ownership of `Global`, so it outlives every local.
    global: Arc<Global>,
    /// Set when this local is destructed; helps catch shutdown bugs.
    destructed: AtomicBool,
    /// First-created local, on the main thread (via `memory_usage_init`).
    is_main: bool,
    /// Bytes in use; can go negative across alloc/free thread pairs. Only
    /// the owning thread modifies it; others may read it for totals.
    mem_in_use: AtomicI64,
    /// Blocks in use; same ownership rules as `mem_in_use`.
    blocks_num: AtomicI64,
    /// `mem_in_use` when the peak was last updated from this thread.
    mem_in_use_during_peak_update: AtomicI64,
}

/// Singleton global state, shared by the static holder and every `Local`.
pub struct Global {
    /// All currently registered locals; guarded by this mutex.
    locals: Mutex<Vec<Arc<Local>>>,
    /// Bytes not tracked by any local (folded in when a thread exits, and
    /// used directly once local counting is switched off at shutdown).
    mem_in_use_outside_locals: AtomicI64,
    /// Blocks not tracked by any local.
    blocks_num_outside_locals: AtomicI64,
    /// Peak memory usage since the last reset.
    peak: AtomicUsize,
}

/// True for most of the program's life; false once it starts exiting.
static USE_LOCAL_COUNTERS: AtomicBool = AtomicBool::new(true);

/// Add to a counter only the owning thread modifies: relaxed load+store is
/// enough and much cheaper than an atomic read-modify-write.
fn local_counter_add(counter: &AtomicI64, delta: i64) -> i64 {
    let value = counter.load(Ordering::Relaxed) + delta;
    counter.store(value, Ordering::Relaxed);
    value
}

/// The static shared `Global` (`get_global_ptr`).
fn get_global_ptr() -> Arc<Global> {
    static GLOBAL: OnceLock<Arc<Global>> = OnceLock::new();
    Arc::clone(GLOBAL.get_or_init(|| {
        Arc::new(Global {
            locals: Mutex::new(Vec::new()),
            mem_in_use_outside_locals: AtomicI64::new(0),
            blocks_num_outside_locals: AtomicI64::new(0),
            peak: AtomicUsize::new(0),
        })
    }))
}

/// Registry modelling thread-local storage: thread id -> its `Local`.
fn local_registry() -> &'static Mutex<HashMap<ThreadId, Arc<Local>>> {
    static REGISTRY: OnceLock<Mutex<HashMap<ThreadId, Arc<Local>>>> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(HashMap::new()))
}

/// `get_local_data`: this thread's `Local`, constructed and registered in
/// the global list on first use. The first local ever created is the main
/// thread's, because it is created through `memory_usage_init`.
fn get_local_data() -> Arc<Local> {
    let id = std::thread::current().id();
    let mut registry = local_registry().lock().expect("local registry poisoned");
    if let Some(local) = registry.get(&id) {
        debug_assert!(
            !local.destructed.load(Ordering::Relaxed),
            "thread-local memory counters accessed after destruction"
        );
        return Arc::clone(local);
    }
    let global = get_global_ptr();
    let local = {
        let mut locals = global.locals.lock().expect("locals mutex poisoned");
        let is_main = locals.is_empty();
        let local = Arc::new(Local {
            global: Arc::clone(&global),
            destructed: AtomicBool::new(false),
            is_main,
            mem_in_use: AtomicI64::new(0),
            blocks_num: AtomicI64::new(0),
            mem_in_use_during_peak_update: AtomicI64::new(0),
        });
        locals.push(Arc::clone(&local));
        local
    };
    registry.insert(id, Arc::clone(&local));
    local
}

/// Model of `Local::~Local` for the current thread: unregister, fold the
/// local counts into the global outside-locals counters (they may be
/// non-zero if other threads still own the memory), and if this is the main
/// local, switch to global counters for the rest of shutdown.
pub fn unregister_local() {
    let id = std::thread::current().id();
    let local = local_registry()
        .lock()
        .expect("local registry poisoned")
        .remove(&id);
    if let Some(local) = local {
        let global = &local.global;
        global
            .locals
            .lock()
            .expect("locals mutex poisoned")
            .retain(|other| !Arc::ptr_eq(other, &local));
        global
            .blocks_num_outside_locals
            .fetch_add(local.blocks_num.load(Ordering::Relaxed), Ordering::Relaxed);
        global
            .mem_in_use_outside_locals
            .fetch_add(local.mem_in_use.load(Ordering::Relaxed), Ordering::Relaxed);
        if local.is_main {
            USE_LOCAL_COUNTERS.store(false, Ordering::Relaxed);
        }
        local.destructed.store(true, Ordering::Relaxed);
    }
}

/// Check current usage against the peak and raise it if needed; also stamp
/// every local so the peak is not recomputed too often.
fn update_global_peak() {
    let global = get_global_ptr();
    let current = memory_usage_current();
    global.peak.fetch_max(current, Ordering::Relaxed);
    let locals = global.locals.lock().expect("locals mutex poisoned");
    for local in locals.iter() {
        debug_assert!(!local.destructed.load(Ordering::Relaxed));
        local.mem_in_use_during_peak_update.store(
            local.mem_in_use.load(Ordering::Relaxed),
            Ordering::Relaxed,
        );
    }
}

/// `memory_usage_init`: initialize static + main-thread local counters.
pub fn memory_usage_init() {
    let _ = get_local_data();
}

/// `memory_usage_block_alloc`: account one allocated block of `size` bytes.
pub fn memory_usage_block_alloc(size: usize) {
    if USE_LOCAL_COUNTERS.load(Ordering::Relaxed) {
        let local = get_local_data();
        local_counter_add(&local.blocks_num, 1);
        let mem_in_use = local_counter_add(&local.mem_in_use, size as i64);
        if mem_in_use - local.mem_in_use_during_peak_update.load(Ordering::Relaxed)
            > PEAK_UPDATE_THRESHOLD
        {
            update_global_peak();
        }
    } else {
        let global = get_global_ptr();
        global.blocks_num_outside_locals.fetch_add(1, Ordering::Relaxed);
        global
            .mem_in_use_outside_locals
            .fetch_add(size as i64, Ordering::Relaxed);
    }
}

/// `memory_usage_block_free`: account one freed block of `size` bytes.
pub fn memory_usage_block_free(size: usize) {
    if USE_LOCAL_COUNTERS.load(Ordering::Relaxed) {
        let local = get_local_data();
        local_counter_add(&local.mem_in_use, -(size as i64));
        local_counter_add(&local.blocks_num, -1);
    } else {
        let global = get_global_ptr();
        global.blocks_num_outside_locals.fetch_sub(1, Ordering::Relaxed);
        global
            .mem_in_use_outside_locals
            .fetch_sub(size as i64, Ordering::Relaxed);
    }
}

/// `memory_usage_block_num`: total active blocks across all threads.
pub fn memory_usage_block_num() -> usize {
    let global = get_global_ptr();
    let locals = global.locals.lock().expect("locals mutex poisoned");
    let mut blocks_num = global.blocks_num_outside_locals.load(Ordering::Relaxed);
    for local in locals.iter() {
        blocks_num += local.blocks_num.load(Ordering::Relaxed);
    }
    blocks_num as usize
}

/// `memory_usage_current`: total bytes currently in use.
pub fn memory_usage_current() -> usize {
    let global = get_global_ptr();
    let locals = global.locals.lock().expect("locals mutex poisoned");
    let mut mem_in_use = global.mem_in_use_outside_locals.load(Ordering::Relaxed);
    for local in locals.iter() {
        mem_in_use += local.mem_in_use.load(Ordering::Relaxed);
    }
    mem_in_use as usize
}

/// `memory_usage_peak`: approximate peak since the last reset (see
/// [`PEAK_UPDATE_THRESHOLD`] for the approximation bound).
pub fn memory_usage_peak() -> usize {
    update_global_peak();
    get_global_ptr().peak.load(Ordering::Relaxed)
}

/// `memory_usage_peak_reset`: restart peak tracking from current usage.
pub fn memory_usage_peak_reset() {
    get_global_ptr()
        .peak
        .store(memory_usage_current(), Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;

    // NOTE: counters are process-global, as upstream; tests assert deltas.
    #[test]
    fn alloc_free_round_trip() {
        memory_usage_init();
        let bytes_before = memory_usage_current();
        let blocks_before = memory_usage_block_num();
        memory_usage_block_alloc(4096);
        memory_usage_block_alloc(1024);
        assert_eq!(memory_usage_current(), bytes_before + 5120);
        assert_eq!(memory_usage_block_num(), blocks_before + 2);
        memory_usage_block_free(4096);
        memory_usage_block_free(1024);
        assert_eq!(memory_usage_current(), bytes_before);
        assert_eq!(memory_usage_block_num(), blocks_before);
    }

    #[test]
    fn peak_tracks_large_allocation_and_resets() {
        memory_usage_init();
        memory_usage_peak_reset();
        let base = memory_usage_current();
        // Above the threshold, so the peak updates during the alloc itself.
        memory_usage_block_alloc(PEAK_UPDATE_THRESHOLD as usize + 4096);
        assert!(memory_usage_peak() >= base + PEAK_UPDATE_THRESHOLD as usize + 4096);
        memory_usage_block_free(PEAK_UPDATE_THRESHOLD as usize + 4096);
        memory_usage_peak_reset();
        assert_eq!(memory_usage_peak(), memory_usage_current());
    }

    #[test]
    fn cross_thread_counts_sum() {
        memory_usage_init();
        let before = memory_usage_current();
        let handle = std::thread::spawn(|| {
            memory_usage_block_alloc(8192);
            // Thread exits without freeing: counts fold into the globals.
            unregister_local();
        });
        handle.join().expect("worker thread");
        assert_eq!(memory_usage_current(), before + 8192);
        // Clean up so other tests see balanced counters.
        memory_usage_block_free(8192);
        assert_eq!(memory_usage_current(), before);
    }

    #[test]
    fn local_is_cache_line_aligned() {
        assert_eq!(core::mem::align_of::<Local>(), 128);
    }
}
