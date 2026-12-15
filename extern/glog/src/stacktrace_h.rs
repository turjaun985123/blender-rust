//! Rust port of upstream `extern/glog/src/stacktrace.h` (Blender extern, third-party).
//! Third-party license: BSD-3-Clause (Google Inc., glog; see extern/glog/COPYING)
//! Original C/C++ body not copied verbatim; public surface and
//! substantive logic re-expressed in safe Rust.
pub const ORIGINAL_PATH: &str = "extern/glog/src/stacktrace.h";
pub const ORIGINAL_LINES: u32 = 61;
pub const STATUS: &str = "written";

// Declaration header: GetStackTrace(result, max_depth, skip_count).
// Implementations live in the stacktrace_*-inl.h ports.
pub type Pc = u64;
pub fn get_stack_trace<F: FnMut(&mut [Pc]) -> usize>(result: &mut [Pc],
        max_depth: i32, skip_count: i32, mut backend: F) -> i32 {
    if max_depth <= 0 || result.is_empty() { return 0; }
    let cap = (max_depth as usize).min(result.len());
    let mut all = vec![0 as Pc; cap + skip_count.max(0) as usize];
    let depth = backend(&mut all).min(all.len());
    let skip = (skip_count.max(0) as usize).min(depth);
    let n = (depth - skip).min(cap);
    result[..n].copy_from_slice(&all[skip..skip + n]);
    n as i32
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn skip_and_cap() {
        let mut out = [0u64; 2];
        let n = get_stack_trace(&mut out, 2, 1, |buf| {
            for (i, v) in buf.iter_mut().enumerate() { *v = 0x100 + i as u64; } buf.len()
        });
        assert_eq!(n, 2); assert_eq!(out, [0x101, 0x102]);
        assert_eq!(get_stack_trace(&mut out, 0, 0, |_| 0), 0);
    }
}
