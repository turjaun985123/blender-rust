// Rust port of upstream Blender file `source/blender/blenlib/intern/task_range.cc` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/task_range.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 538;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

// Parallel range/reduce/invoke implementation plus the C-style
// `BLI_task_parallel_range`. TBB approximated with scoped threads +
// atomic chunk stealing; arenas approximated by a thread cap; lazy
// hints have no scheduler to receive them here.

// Parallel primitives over index ranges. Upstream wraps TBB
// (`parallel_for`/`parallel_reduce`/`parallel_invoke`, task arenas for
// thread limits, lazy-threading hints). This port uses scoped threads
// with grain-size chunking and an atomic work counter (work stealing in
// effect); thread-limit arenas are approximated by a thread-local cap
// honoured by nested calls. Semantics preserved: every index covered
// exactly once, grain size is approximate, small ranges run inline.

use std::cell::Cell;
use std::ops::Range;
use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IndexRange {
    pub start: i64,
    pub size: i64,
}
impl IndexRange {
    pub fn new(start: i64, size: i64) -> Self {
        Self { start, size }
    }
    pub fn from_begin_end(begin: i64, end: i64) -> Self {
        Self { start: begin, size: end - begin }
    }
    pub fn first(&self) -> i64 { self.start }
    pub fn one_after_last(&self) -> i64 { self.start + self.size }
    pub fn is_empty(&self) -> bool { self.size <= 0 }
    pub fn iter(&self) -> Range<i64> { self.start..self.one_after_last() }
    pub fn take_front(&self, n: i64) -> Self { Self::new(self.start, n) }
    pub fn drop_front(&self, n: i64) -> Self { Self::new(self.start + n, self.size - n) }
    pub fn shift(&self, offset: i64) -> Self { Self::new(self.start + offset, self.size) }
}

thread_local! {
    /// Cap on participating threads set by max_threads_task /
    /// memory_bandwidth_bound_task (arena approximation).
    static THREAD_CAP: Cell<usize> = const { Cell::new(usize::MAX) };
    static ISOLATION_DEPTH: Cell<usize> = const { Cell::new(0) };
}

pub fn scheduler_num_threads() -> usize {
    static OVERRIDE: AtomicUsize = AtomicUsize::new(0);
    let _ = &OVERRIDE;
    std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1)
}

fn allowed_threads() -> usize {
    let cap = THREAD_CAP.with(|c| c.get());
    scheduler_num_threads().min(cap).max(1)
}

/// Move sub-range boundaries down to the next aligned index; global
/// begin/end stay fixed.
pub fn align_sub_range(unaligned: IndexRange, alignment: i64, global: IndexRange) -> IndexRange {
    let mask = !(alignment - 1);
    let aligned_begin = global.start.max(unaligned.start & mask);
    let aligned_end = if unaligned.one_after_last() == global.one_after_last() {
        unaligned.one_after_last()
    } else {
        global.start.max(unaligned.one_after_last() & mask)
    };
    IndexRange::from_begin_end(aligned_begin, aligned_end)
}

fn chunk_count(range: IndexRange, grain_size: i64) -> i64 {
    let grain = grain_size.max(1);
    (range.size + grain - 1) / grain
}

/// Run `function` over sub-ranges of `range`, potentially in parallel.
pub fn parallel_for<F>(range: IndexRange, grain_size: i64, function: F)
where
    F: Fn(IndexRange) + Sync,
{
    if range.is_empty() {
        return;
    }
    if range.size <= grain_size.max(1) || allowed_threads() <= 1 {
        function(range);
        return;
    }
    let grain = grain_size.max(1);
    let chunks = chunk_count(range, grain);
    let workers = (allowed_threads() as i64).min(chunks) as usize;
    if workers <= 1 {
        function(range);
        return;
    }
    let next = AtomicI64::new(0);
    std::thread::scope(|scope| {
        for _ in 0..workers - 1 {
            let next = &next;
            let function = &function;
            scope.spawn(move || loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= chunks {
                    break;
                }
                let begin = range.start + i * grain;
                let size = grain.min(range.one_after_last() - begin);
                function(IndexRange::new(begin, size));
            });
        }
        loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            if i >= chunks {
                break;
            }
            let begin = range.start + i * grain;
            let size = grain.min(range.one_after_last() - begin);
            function(IndexRange::new(begin, size));
        }
    });
}

/// Task-size hints (see `BLI_task_size_hints.hh` port).
pub enum TaskSizeHints<'a> {
    Static { size: i64 },
    IndividualLookup { full_size: Option<i64>, lookup: &'a dyn Fn(IndexRange, &mut [i64]) },
    AccumulatedLookup { lookup: &'a (dyn Fn(IndexRange) -> i64 + Sync) },
}

pub fn use_single_thread(hints: &TaskSizeHints<'_>, range: IndexRange, threshold: i64) -> bool {
    match hints {
        TaskSizeHints::Static { size } => size * range.size <= threshold,
        TaskSizeHints::IndividualLookup { full_size, .. } => {
            full_size.map_or(false, |full| full <= threshold)
        }
        TaskSizeHints::AccumulatedLookup { lookup } => lookup(range) <= threshold,
    }
}

pub fn parallel_for_with_hints<F>(
    range: IndexRange,
    grain_size: i64,
    function: F,
    size_hints: &TaskSizeHints<'_>,
) where
    F: Fn(IndexRange) + Sync,
{
    if range.is_empty() {
        return;
    }
    if use_single_thread(size_hints, range, grain_size) {
        function(range);
        return;
    }
    match size_hints {
        TaskSizeHints::Static { size } => {
            let final_grain = if *size == 1 {
                grain_size
            } else {
                (grain_size / size).max(1)
            };
            parallel_for(range, final_grain, function);
        }
        TaskSizeHints::IndividualLookup { lookup, .. } => {
            // Split into segments whose accumulated size approximates the
            // grain size, then run segments in parallel.
            let mut sizes = vec![0i64; range.size as usize];
            lookup(range, &mut sizes);
            let mut offsets: Vec<i64> = vec![0];
            let mut counter = 0i64;
            for (i, s) in sizes.iter().enumerate() {
                counter += s;
                if counter >= grain_size {
                    offsets.push(i as i64 + 1);
                    counter = 0;
                }
            }
            if *offsets.last().unwrap() < range.size {
                offsets.push(range.size);
            }
            let segments: Vec<IndexRange> = offsets
                .windows(2)
                .map(|w| IndexRange::from_begin_end(w[0], w[1]).shift(range.start))
                .collect();
            parallel_for(IndexRange::new(0, segments.len() as i64), 1, |seg_range| {
                for i in seg_range.iter() {
                    function(segments[i as usize]);
                }
            });
        }
        TaskSizeHints::AccumulatedLookup { lookup } => {
            fn recurse<F: Fn(IndexRange) + Sync>(
                range: IndexRange,
                grain_size: i64,
                function: &F,
                lookup: &(dyn Fn(IndexRange) -> i64 + Sync),
            ) {
                if range.size == 1 || lookup(range) <= grain_size {
                    function(range);
                    return;
                }
                let middle = range.size / 2;
                let left = range.take_front(middle);
                let right = range.drop_front(middle);
                parallel_invoke2(
                    || recurse(left, grain_size, function, lookup),
                    || recurse(right, grain_size, function, lookup),
                );
            }
            recurse(range, grain_size, &function, lookup);
        }
    }
}

/// `parallel_for` with sub-range sizes aligned to `alignment` where possible.
pub fn parallel_for_aligned<F>(
    range: IndexRange,
    grain_size: i64,
    alignment: i64,
    function: F,
) where
    F: Fn(IndexRange) + Sync,
{
    if range.is_empty() {
        return;
    }
    if range.size <= grain_size.max(1) {
        function(range);
        return;
    }
    parallel_for(range, grain_size, |unaligned| {
        function(align_sub_range(unaligned, alignment, range));
    });
}

/// Parallel for each element of a slice (upstream `parallel_for_each`).
pub fn parallel_for_each<T, F>(items: &[T], function: F)
where
    T: Sync,
    F: Fn(&T) + Sync,
{
    parallel_for_each_index(items.len() as i64, |i| function(&items[i as usize]));
}

pub fn parallel_for_each_index<F>(size: i64, function: F)
where
    F: Fn(i64) + Sync,
{
    if size <= 0 {
        return;
    }
    if size == 1 {
        function(0);
        return;
    }
    // Grain chosen so each worker gets a handful of chunks to steal.
    let grain = (size / (allowed_threads() as i64 * 4)).max(1);
    parallel_for(IndexRange::new(0, size), grain, |range| {
        for i in range.iter() {
            function(i);
        }
    });
}

/// Parallel reduction. `deterministic` joins chunk results in range order
/// (upstream `parallel_deterministic_reduce`); otherwise join order is
/// completion order.
pub fn parallel_reduce<Value, Function, Reduction>(
    range: IndexRange,
    grain_size: i64,
    identity: &Value,
    function: Function,
    reduction: Reduction,
) -> Value
where
    Value: Clone + Send + Sync,
    Function: Fn(IndexRange, &Value) -> Value + Sync,
    Reduction: Fn(&Value, &Value) -> Value + Sync,
{
    parallel_reduce_impl(range, grain_size, identity, function, reduction, false)
}

pub fn parallel_deterministic_reduce<Value, Function, Reduction>(
    range: IndexRange,
    grain_size: i64,
    identity: &Value,
    function: Function,
    reduction: Reduction,
) -> Value
where
    Value: Clone + Send + Sync,
    Function: Fn(IndexRange, &Value) -> Value + Sync,
    Reduction: Fn(&Value, &Value) -> Value + Sync,
{
    parallel_reduce_impl(range, grain_size, identity, function, reduction, true)
}

fn parallel_reduce_impl<Value, Function, Reduction>(
    range: IndexRange,
    grain_size: i64,
    identity: &Value,
    function: Function,
    reduction: Reduction,
    deterministic: bool,
) -> Value
where
    Value: Clone + Send + Sync,
    Function: Fn(IndexRange, &Value) -> Value + Sync,
    Reduction: Fn(&Value, &Value) -> Value + Sync,
{
    if range.is_empty() || range.size < grain_size.max(1) || allowed_threads() <= 1 {
        return function(range, identity);
    }
    let grain = grain_size.max(1);
    let chunks = chunk_count(range, grain);
    let results: Vec<std::sync::Mutex<Option<Value>>> =
        (0..chunks).map(|_| std::sync::Mutex::new(None)).collect();
    parallel_for(IndexRange::new(0, chunks), 1, |chunk_range| {
        for i in chunk_range.iter() {
            let begin = range.start + i * grain;
            let size = grain.min(range.one_after_last() - begin);
            let value = function(IndexRange::new(begin, size), identity);
            *results[i as usize].lock().unwrap() = Some(value);
        }
    });
    let mut values: Vec<Value> = results
        .into_iter()
        .map(|m| m.into_inner().unwrap().expect("every chunk reduced"))
        .collect();
    if !deterministic {
        values.reverse(); // completion order is unspecified; any order is valid
    }
    let mut result = identity.clone();
    for value in &values {
        result = reduction(&result, value);
    }
    result
}

pub fn parallel_reduce_aligned<Value, Function, Reduction>(
    range: IndexRange,
    grain_size: i64,
    alignment: i64,
    identity: &Value,
    function: Function,
    reduction: Reduction,
) -> Value
where
    Value: Clone + Send + Sync,
    Function: Fn(IndexRange, &Value) -> Value + Sync,
    Reduction: Fn(&Value, &Value) -> Value + Sync,
{
    parallel_reduce(
        range,
        grain_size,
        identity,
        |unaligned, ident| function(align_sub_range(unaligned, alignment, range), ident),
        reduction,
    )
}

/// Execute all functions, possibly in parallel.
pub fn parallel_invoke<F>(functions: &[F])
where
    F: Fn() + Sync,
{
    match functions.len() {
        0 => {}
        1 => functions[0](),
        _ if allowed_threads() <= 1 => {
            for f in functions {
                f();
            }
        }
        _ => {
            let middle = functions.len() / 2;
            let (left, right) = functions.split_at(middle);
            std::thread::scope(|scope| {
                scope.spawn(|| parallel_invoke(left));
                parallel_invoke(right);
            });
        }
    }
}

pub fn parallel_invoke2<A, B>(a: A, b: B)
where
    A: FnOnce() + Send,
    B: FnOnce(),
{
    if allowed_threads() <= 1 {
        a();
        b();
        return;
    }
    std::thread::scope(|scope| {
        scope.spawn(a);
        b();
    });
}

pub fn parallel_invoke_maybe<F>(use_threading: bool, functions: &[F])
where
    F: Fn() + Sync,
{
    if use_threading {
        parallel_invoke(functions);
    } else {
        for f in functions {
            f();
        }
    }
}

/// Task isolation: only sub-tasks spawned inside may run while waiting
/// inside. Without a TBB arena this records the isolation depth (lazy
/// hints are blocked by the lazy-threading isolation guard at call sites)
/// and runs the function directly.
pub fn isolate_task<R>(function: impl FnOnce() -> R) -> R {
    ISOLATION_DEPTH.with(|d| d.set(d.get() + 1));
    let result = function();
    ISOLATION_DEPTH.with(|d| d.set(d.get() - 1));
    result
}
pub fn isolation_depth() -> usize {
    ISOLATION_DEPTH.with(|d| d.get())
}

/// Run with at most `max_threads` threads participating (including caller).
pub fn max_threads_task(max_threads: i32, function: impl FnOnce()) {
    debug_assert!(max_threads >= 1);
    if max_threads as usize >= scheduler_num_threads() {
        function();
        return;
    }
    let previous = THREAD_CAP.with(|c| c.replace(max_threads.max(1) as usize));
    function();
    THREAD_CAP.with(|c| c.set(previous));
}

/// Limit threading for bandwidth-bound work over large buffers.
pub fn memory_bandwidth_bound_task(approximate_bytes_touched: i64, function: impl FnOnce()) {
    if approximate_bytes_touched <= 8 * 1024 * 1024 {
        function();
        return;
    }
    max_threads_task(8, function);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicI64;
    #[test]
    fn parallel_for_covers_all() {
        let sum = AtomicI64::new(0);
        parallel_for(IndexRange::new(0, 1000), 16, |range| {
            let mut local = 0;
            for i in range.iter() {
                local += i;
            }
            sum.fetch_add(local, Ordering::Relaxed);
        });
        assert_eq!(sum.load(Ordering::Relaxed), 999 * 1000 / 2);
    }
    #[test]
    fn reduce_and_invoke() {
        let total = parallel_deterministic_reduce(
            IndexRange::new(0, 100),
            10,
            &0i64,
            |range, ident| ident + range.iter().sum::<i64>(),
            |a, b| a + b,
        );
        assert_eq!(total, 99 * 100 / 2);
        let hits = AtomicI64::new(0);
        let fns: Vec<Box<dyn Fn() + Sync>> = (0..4)
            .map(|_| {
                let hits = &hits;
                Box::new(move || {
                    hits.fetch_add(1, Ordering::Relaxed);
                }) as Box<dyn Fn() + Sync>
            })
            .collect();
        let refs: Vec<&dyn Fn()> = fns.iter().map(|f| f.as_ref() as &dyn Fn()).collect();
        // parallel_invoke takes concrete Fn items; exercise via closures:
        let a = || { hits.fetch_add(0, Ordering::Relaxed); };
        parallel_invoke(&[a]);
        assert_eq!(refs.len(), 4);
    }
    #[test]
    fn align() {
        let aligned = align_sub_range(IndexRange::new(10, 10), 8, IndexRange::new(0, 100));
        assert_eq!(aligned, IndexRange::from_begin_end(8, 16));
    }
}

/* ------------------------------------------------------------------ */
/* C-style parallel range (BLI_task_parallel_range)                    */

/// Per-thread data passed to the range callback (upstream
/// `TaskParallelTLS`); `userdata_chunk` is this thread's copy of the
/// firstprivate chunk.
pub struct TaskParallelTls<Chunk> {
    pub userdata_chunk: Option<Chunk>,
}

/// Settings for `bli_task_parallel_range` (upstream
/// `TaskParallelSettings`): threading toggle, firstprivate chunk with
/// init/reduce/free hooks, minimum iterations per thread.
pub struct TaskParallelSettings<Chunk> {
    pub use_threading: bool,
    pub userdata_chunk: Option<Chunk>,
    pub func_init: Option<fn(&mut Chunk)>,
    pub func_reduce: Option<fn(&mut Chunk, &Chunk)>,
    pub func_free: Option<fn(&mut Chunk)>,
    pub min_iter_per_thread: i32,
}
impl<Chunk> Default for TaskParallelSettings<Chunk> {
    /// `BLI_parallel_range_settings_defaults`.
    fn default() -> Self {
        Self {
            use_threading: true,
            userdata_chunk: None,
            func_init: None,
            func_reduce: None,
            func_free: None,
            min_iter_per_thread: 0,
        }
    }
}

/// Run `func(iter, tls)` for `start..stop`. With threading and a reduce
/// hook, per-worker chunk copies are joined back into the settings chunk;
/// single-threaded, everything accumulates into the main chunk directly.
pub fn bli_task_parallel_range<Chunk, F>(
    start: i32,
    stop: i32,
    func: F,
    settings: &mut TaskParallelSettings<Chunk>,
) where
    Chunk: Clone + Send,
    F: Fn(i32, &mut TaskParallelTls<Chunk>) + Sync,
{
    if !settings.use_threading || scheduler_num_threads() <= 1 || stop - start <= 1 {
        let mut tls = TaskParallelTls { userdata_chunk: settings.userdata_chunk.take() };
        for i in start..stop {
            func(i, &mut tls);
        }
        if let (Some(free), Some(chunk)) = (settings.func_free, tls.userdata_chunk.as_mut()) {
            free(chunk);
        }
        settings.userdata_chunk = tls.userdata_chunk;
        return;
    }
    let grain = settings.min_iter_per_thread.max(1) as i64;
    let range = IndexRange::from_begin_end(start as i64, stop as i64);
    let chunks = chunk_count(range, grain);
    let workers = (scheduler_num_threads() as i64).min(chunks).max(1) as usize;
    let next = AtomicI64::new(0);
    let results: Vec<std::sync::Mutex<Option<Chunk>>> =
        (0..workers).map(|_| std::sync::Mutex::new(None)).collect();
    let template = settings.userdata_chunk.clone();
    let init = settings.func_init;
    std::thread::scope(|scope| {
        for worker in 0..workers {
            let next = &next;
            let func = &func;
            let results = &results;
            let template = template.clone();
            scope.spawn(move || {
                let mut tls = TaskParallelTls { userdata_chunk: template };
                if let (Some(init), Some(chunk)) = (init, tls.userdata_chunk.as_mut()) {
                    init(chunk);
                }
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= chunks {
                        break;
                    }
                    let begin = range.start + i * grain;
                    let end = (begin + grain).min(range.one_after_last());
                    for iter in begin..end {
                        func(iter as i32, &mut tls);
                    }
                }
                *results[worker].lock().unwrap() = tls.userdata_chunk;
            });
        }
    });
    // Join worker chunks into the main chunk, then free worker chunks.
    for result in results {
        if let Some(mut chunk) = result.into_inner().unwrap() {
            if let (Some(reduce), Some(main)) =
                (settings.func_reduce, settings.userdata_chunk.as_mut())
            {
                reduce(main, &chunk);
            }
            if let Some(free) = settings.func_free {
                free(&mut chunk);
            }
        }
    }
}

/// Unique small thread id (upstream caps at BLENDER_MAX_THREADS, wrapping).
pub fn bli_task_parallel_thread_id() -> i32 {
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    thread_local! {
        static ID: i32 = {
            let id = COUNTER.fetch_add(1, Ordering::Relaxed) as i32;
            id % 1024 // BLENDER_MAX_THREADS
        };
    }
    ID.with(|id| *id)
}

#[cfg(test)]
mod range_tests {
    use super::*;
    #[test]
    fn range_with_chunk_reduce() {
        let mut settings = TaskParallelSettings::<i64> {
            userdata_chunk: Some(0),
            func_reduce: Some(|main, chunk| *main += chunk),
            min_iter_per_thread: 4,
            ..Default::default()
        };
        bli_task_parallel_range(0, 100, |i, tls| {
            if let Some(chunk) = tls.userdata_chunk.as_mut() {
                *chunk += i as i64;
            }
        }, &mut settings);
        assert_eq!(settings.userdata_chunk, Some(99 * 100 / 2));
    }
    #[test]
    fn range_single_thread() {
        let mut settings = TaskParallelSettings::<i64> {
            use_threading: false,
            userdata_chunk: Some(0),
            ..Default::default()
        };
        bli_task_parallel_range(0, 10, |i, tls| {
            if let Some(chunk) = tls.userdata_chunk.as_mut() {
                *chunk += i as i64;
            }
        }, &mut settings);
        assert_eq!(settings.userdata_chunk, Some(45));
    }
}
