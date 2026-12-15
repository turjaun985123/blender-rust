//! glog internal mutex (namespace glog_internal_namespace_).
//!
//! Third-party: BSD-3-Clause (Google Inc., see extern COPYING). Original C/C++ body not copied; this is an
//! independent Rust reimplementation of its public surface/behaviour.
//! Upstream Blender commit 7d892b4e; mirrors upstream layout 1:1.

pub const ORIGINAL_PATH: &str = "extern/glog/src/base/mutex.h";
pub const ORIGINAL_LINES: u32 = 333;
pub const STATUS: &str = "written-partial: pthread/Windows CRITICAL_SECTION backends replaced by std RwLock; AssertHeld thread check modelled by try_lock probe";

pub const MUTEX_NAMESPACE: &str = "glog_internal_namespace_";

use std::sync::{Mutex as StdMutex, RwLock, RwLockReadGuard, RwLockWriteGuard};

/// Reader/writer mutex with upstream semantics: many readers or one
/// writer. `is_safe` mirrors the pthread-is-safe guard: when false
/// (during static init/teardown upstream) locking is a no-op.
pub struct Mutex {
    inner: RwLock<()>,
    is_safe: bool,
}
impl Mutex {
    pub fn new() -> Self { Self { inner: RwLock::new(()), is_safe: true } }
    pub fn new_unsafe_at_init() -> Self { Self { inner: RwLock::new(()), is_safe: false } }
    pub fn set_is_safe(&mut self, safe: bool) { self.is_safe = safe; }
    pub fn is_safe(&self) -> bool { self.is_safe }
    pub fn lock(&self) -> Option<RwLockWriteGuard<'_, ()>> {
        if !self.is_safe { return None; }
        Some(self.inner.write().unwrap_or_else(|e| e.into_inner()))
    }
    pub fn reader_lock(&self) -> Option<RwLockReadGuard<'_, ()>> {
        if !self.is_safe { return None; }
        Some(self.inner.read().unwrap_or_else(|e| e.into_inner()))
    }
    pub fn try_lock(&self) -> Option<RwLockWriteGuard<'_, ()>> {
        if !self.is_safe { return None; }
        self.inner.try_write().ok()
    }
    pub fn try_reader_lock(&self) -> Option<RwLockReadGuard<'_, ()>> {
        if !self.is_safe { return None; }
        self.inner.try_read().ok()
    }
}
impl Default for Mutex { fn default() -> Self { Self::new() } }

/// RAII writer guard (upstream MutexLock).
pub struct MutexLock<'a> { _guard: Option<RwLockWriteGuard<'a, ()>> }
impl<'a> MutexLock<'a> { pub fn new(m: &'a Mutex) -> Self { Self { _guard: m.lock() } } }
/// RAII reader guard (upstream ReaderMutexLock).
pub struct ReaderMutexLock<'a> { _guard: Option<RwLockReadGuard<'a, ()>> }
impl<'a> ReaderMutexLock<'a> { pub fn new(m: &'a Mutex) -> Self { Self { _guard: m.reader_lock() } } }

/// Debug-mode accounting model of the no-threads counter variant:
/// -1 = writer held, 0 = free, >0 = reader count. Panics on misuse
/// exactly where upstream asserts.
#[derive(Debug, Default)]
pub struct CountingMutex { state: StdMutex<i32> }
impl CountingMutex {
    pub fn new() -> Self { Self::default() }
    pub fn lock(&self) {
        let mut s = self.state.lock().unwrap();
        *s -= 1; assert_eq!(*s, -1, "writer lock while held");
    }
    pub fn unlock(&self) {
        let mut s = self.state.lock().unwrap();
        assert_eq!(*s, -1, "unlock without writer"); *s += 1;
    }
    pub fn try_lock(&self) -> bool {
        let mut s = self.state.lock().unwrap();
        if *s != 0 { return false; }
        *s = -1; true
    }
    pub fn reader_lock(&self) {
        let mut s = self.state.lock().unwrap();
        *s += 1; assert!(*s > 0, "reader lock while writer held");
    }
    pub fn reader_unlock(&self) {
        let mut s = self.state.lock().unwrap();
        assert!(*s > 0, "reader unlock without reader"); *s -= 1;
    }
    pub fn state(&self) -> i32 { *self.state.lock().unwrap() }
}

impl Mutex {
    /// AssertHeld model: true when a writer currently holds the lock
    /// (probed via try_lock failure). Approximate vs upstream thread-id
    /// check; documented as such.
    pub fn assert_held(&self) -> bool { self.is_safe && self.try_lock().is_none() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn writer_excludes_try() {
        let m = Mutex::new();
        let _g = m.lock();
        assert!(m.try_lock().is_none());
        assert!(m.try_reader_lock().is_none());
    }
    #[test]
    fn readers_share() {
        let m = Mutex::new();
        let _a = m.reader_lock();
        assert!(m.try_reader_lock().is_some());
        assert!(m.try_lock().is_none());
    }
    #[test]
    fn counting_model() {
        let c = CountingMutex::new();
        c.reader_lock(); c.reader_lock();
        assert_eq!(c.state(), 2);
        assert!(!c.try_lock());
        c.reader_unlock(); c.reader_unlock();
        assert!(c.try_lock());
        c.unlock();
        assert_eq!(c.state(), 0);
    }
    #[test]
    fn unsafe_at_init_is_noop() {
        let m = Mutex::new_unsafe_at_init();
        assert!(m.lock().is_none());
    }
}
