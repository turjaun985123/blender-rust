// Rust port of upstream Blender file `source/blender/blenlib/intern/task_iterator.cc` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/task_iterator.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 160;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";


// Parallel iteration over mempool items: `threads + 2` tasks pull items
// from a thread-safe iterator. Here items are a slice of item handles
// claimed via an atomic counter (the mempool itself is another file);
// per-task firstprivate chunks follow the same init/reduce/free pattern.
//
// Omissions: `BLI_mempool` internals and the alloca chunk array; items
// are borrowed references instead of `MempoolIterData *`.

use std::sync::atomic::{AtomicUsize, Ordering};

pub struct TaskParallelTls<Chunk> {
    pub userdata_chunk: Option<Chunk>,
}

pub struct TaskParallelSettings<Chunk> {
    pub use_threading: bool,
    pub userdata_chunk: Option<Chunk>,
    pub func_init: Option<fn(&mut Chunk)>,
    pub func_reduce: Option<fn(&mut Chunk, &Chunk)>,
    pub func_free: Option<fn(&mut Chunk)>,
    pub min_iter_per_thread: i32,
}
impl<Chunk> Default for TaskParallelSettings<Chunk> {
    /// `BLI_parallel_mempool_settings_defaults`.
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

fn scheduler_threads() -> usize {
    std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1)
}

/// Run `func(item, tls)` over all items, potentially in parallel.
pub fn bli_task_parallel_mempool<Item, Chunk, F>(
    items: &[Item],
    func: F,
    settings: &mut TaskParallelSettings<Chunk>,
) where
    Item: Sync,
    Chunk: Clone + Send,
    F: Fn(&Item, &mut TaskParallelTls<Chunk>) + Sync,
{
    if items.is_empty() {
        return;
    }
    if !settings.use_threading {
        let mut tls = TaskParallelTls { userdata_chunk: settings.userdata_chunk.take() };
        if let (Some(init), Some(chunk)) = (settings.func_init, tls.userdata_chunk.as_mut()) {
            init(chunk);
        }
        for item in items {
            func(item, &mut tls);
        }
        if let (Some(free), Some(chunk)) = (settings.func_free, tls.userdata_chunk.as_mut()) {
            free(chunk);
        }
        settings.userdata_chunk = tls.userdata_chunk;
        return;
    }
    // tasks_num = threads + 2, each pulling the next item.
    let tasks_num = (scheduler_threads() + 2).min(items.len());
    let next = AtomicUsize::new(0);
    let results: Vec<std::sync::Mutex<Option<Chunk>>> =
        (0..tasks_num).map(|_| std::sync::Mutex::new(None)).collect();
    // Clone the firstprivate chunk per task up front and move each
    // clone into its thread: sharing `&Option<Chunk>` across threads
    // would require `Chunk: Sync`, but chunks are per-task state and
    // only need `Chunk: Send` (already bounded) to move in.
    let templates: Vec<Option<Chunk>> =
        (0..tasks_num).map(|_| settings.userdata_chunk.clone()).collect();
    let init = settings.func_init;
    std::thread::scope(|scope| {
        for (task, template) in templates.into_iter().enumerate() {
            let next = &next;
            let func = &func;
            let results = &results;
            scope.spawn(move || {
                let mut tls = TaskParallelTls { userdata_chunk: template };
                if let (Some(init), Some(chunk)) = (init, tls.userdata_chunk.as_mut()) {
                    init(chunk);
                }
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= items.len() {
                        break;
                    }
                    func(&items[i], &mut tls);
                }
                *results[task].lock().unwrap() = tls.userdata_chunk;
            });
        }
    });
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mempool_parallel_sum() {
        let items: Vec<i64> = (0..100).collect();
        let mut settings = TaskParallelSettings::<i64> {
            userdata_chunk: Some(0),
            func_reduce: Some(|main, chunk| *main += chunk),
            ..Default::default()
        };
        bli_task_parallel_mempool(&items, |item, tls| {
            if let Some(chunk) = tls.userdata_chunk.as_mut() {
                *chunk += item;
            }
        }, &mut settings);
        assert_eq!(settings.userdata_chunk, Some(99 * 100 / 2));
    }
    #[test]
    fn mempool_empty_and_serial() {
        let mut settings = TaskParallelSettings::<i64>::default();
        bli_task_parallel_mempool(&[] as &[i64], |_, _| panic!("no items"), &mut settings);
        let mut settings = TaskParallelSettings::<i64> {
            use_threading: false,
            userdata_chunk: Some(0),
            ..Default::default()
        };
        bli_task_parallel_mempool(&[1, 2, 3], |item, tls| {
            if let Some(chunk) = tls.userdata_chunk.as_mut() {
                *chunk += item;
            }
        }, &mut settings);
        assert_eq!(settings.userdata_chunk, Some(6));
    }
}
