//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/bits/lock.h`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
//! Original selects pthread / Win32 / no-op Lock by config macro; Rust
//! always uses a real `std::sync::Mutex`, which subsumes all three.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/bits/lock.h";
pub const ORIGINAL_LINES: u32 = 65;
pub const STATUS: &str = "written";
use std::sync::{Mutex, MutexGuard, TryLockError};
/// Mutual-exclusion lock (original `lemon::bits::Lock`).
#[derive(Debug, Default)]
pub struct Lock { inner: Mutex<()> }
impl Lock {
    pub fn new() -> Self { Self { inner: Mutex::new(()) } }
    pub fn lock(&self) -> MutexGuard<'_, ()> { self.inner.lock().unwrap_or_else(|e| e.into_inner()) }
    pub fn try_lock(&self) -> Option<MutexGuard<'_, ()>> {
        match self.inner.try_lock() {
            Ok(g) => Some(g),
            Err(TryLockError::Poisoned(e)) => Some(e.into_inner()),
            Err(TryLockError::WouldBlock) => None,
        }
    }
    pub fn is_locked(&self) -> bool { self.try_lock().is_none() }
    pub fn with<R>(&self, f: impl FnOnce() -> R) -> R { let _g = self.lock(); f() }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lock_excludes_and_releases() {
        let l = Lock::new();
        assert!(!l.is_locked());
        let g = l.lock();
        assert!(l.try_lock().is_none());
        drop(g);
        assert_eq!(l.with(|| 42), 42);
    }
}
