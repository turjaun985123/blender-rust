//! Rust port of upstream Blender file `intern/libmv/libmv/threading/parallel_for.h`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! parallel_for(first,last,f): upstream TBB if LIBMV_USE_TBB_THREADS,
//! else OpenMP static schedule, else serial. Here chunked scoped
//! threads with the same index-range semantics.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/threading/parallel_for.h";
pub const ORIGINAL_LINES: u32 = 60;
pub const STATUS: &str = "written-partial: TBB/OpenMP backends replaced by std::thread scoped workers";

/// Apply `f` to every index in [first, last). Work is split into
/// contiguous chunks across available cores (static schedule).
pub fn parallel_for<F>(first: i64, last: i64, f: F)
where F: Fn(i64) + Sync {
    if last <= first { return; }
    let n = (last-first) as usize;
    let threads = std::thread::available_parallelism()
        .map(|v| v.get()).unwrap_or(1).min(n);
    if threads <= 1 {
        for i in first..last { f(i); }
        return;
    }
    let chunk = n.div_ceil(threads);
    std::thread::scope(|scope| {
        let mut start = first;
        while start < last {
            let end = (start + chunk as i64).min(last);
            let f = &f;
            scope.spawn(move || {
                for i in start..end { f(i); }
            });
            start = end;
        }
    });
}
/// Serial fallback, matching the no-TBB/no-OpenMP upstream build.
pub fn parallel_for_serial<F: Fn(i64)>(first: i64, last: i64, f: F) {
    for i in first..last { f(i); }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    #[test]
    fn covers_range_exactly_once() {
        let data = Mutex::new(Vec::new());
        parallel_for(0, 100, |i| data.lock().unwrap().push(i));
        let mut v = data.into_inner().unwrap();
        v.sort_unstable();
        assert_eq!(v, (0..100).collect::<Vec<_>>());
    }
    #[test]
    fn empty_and_reversed_ranges() {
        parallel_for(5, 5, |_| panic!("must not run"));
        parallel_for(5, 0, |_| panic!("must not run"));
    }
}
