//! Rust port of upstream Blender file `intern/libmv/libmv/threading/parallel_for_test.cc`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! ParallelFor.SimpleRange: 100 elements pushed under a mutex from
//! parallel_for, sorted, each data[i] == i.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/threading/parallel_for_test.cc";
pub const ORIGINAL_LINES: u32 = 49;
pub const STATUS: &str = "written";

pub fn parallel_for<F>(first: i64, last: i64, f: F)
where F: Fn(i64) + Sync {
    if last <= first { return; }
    let n = (last-first) as usize;
    let threads = std::thread::available_parallelism()
        .map(|v| v.get()).unwrap_or(1).min(n);
    if threads <= 1 { for i in first..last { f(i); } return; }
    let chunk = n.div_ceil(threads);
    std::thread::scope(|scope| {
        let mut start = first;
        while start < last {
            let end = (start+chunk as i64).min(last);
            let f = &f;
            scope.spawn(move || for i in start..end { f(i); });
            start = end;
        }
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    #[test]
    fn simple_range() {
        let num_elements = 100;
        let data = Mutex::new(Vec::new());
        parallel_for(0, num_elements, |i| {
            data.lock().unwrap().push(i);
        });
        let mut data = data.into_inner().unwrap();
        data.sort_unstable();
        assert_eq!(data.len(), 100);
        for i in 0..num_elements {
            assert_eq!(data[i as usize], i);
        }
    }
}
