//! Declarations of the C thread-pool API (create/free).
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/bindings/C/AUD_ThreadPool.h` (40 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/C/AUD_ThreadPool.h";
pub const ORIGINAL_LINES: u32 = 40;
pub const STATUS: &str = "written";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AudThreadPoolHandle(pub u64);
pub const FUNCTION_NAMES: [&str; 2] = ["AUD_ThreadPool_create", "AUD_ThreadPool_free"];
/// Suggested worker count: caller request, else hardware parallelism, capped.
pub fn resolve_thread_count(requested: i32, hardware: usize) -> usize {
    if requested > 0 { (requested as usize).min(256) }
    else if hardware > 0 { hardware.min(256) } else { 1 }
}
pub trait ThreadPoolApi {
    fn thread_count(&self) -> usize;
    fn submit_boxed(&self, job: Box<dyn FnOnce() + Send>) -> bool;
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn counts() {
        assert_eq!(resolve_thread_count(4, 8), 4);
        assert_eq!(resolve_thread_count(0, 8), 8);
        assert_eq!(resolve_thread_count(-1, 0), 1);
        assert_eq!(resolve_thread_count(9999, 8), 256);
    }
}
