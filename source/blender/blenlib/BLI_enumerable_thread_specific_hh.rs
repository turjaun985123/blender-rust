// Rust port of upstream Blender file `source/blender/blenlib/BLI_enumerable_thread_specific.hh` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_enumerable_thread_specific.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 112;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";


// Per-thread values enumerable from any thread (wrapper over TBB's
// `enumerable_thread_specific`, with a mutex+map fallback upstream).
// Rust version: values are boxed once per thread id and never move;
// iteration snapshots references under the lock.
//
// Omissions: `local()` returns a guard rather than `&mut T` (the value is
// behind a lock); no TBB fast path.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

fn next_thread_id() -> usize {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    thread_local! {
        static ID: usize = NEXT.fetch_add(1, Ordering::Relaxed);
    }
    ID.with(|id| *id)
}

pub struct EnumerableThreadSpecific<T> {
    values: Mutex<HashMap<usize, Arc<Mutex<T>>>>,
    initializer: Box<dyn Fn() -> T + Send + Sync>,
}

impl<T: Default + 'static> Default for EnumerableThreadSpecific<T> {
    fn default() -> Self {
        Self::new()
    }
}
impl<T: Default + 'static> EnumerableThreadSpecific<T> {
    pub fn new() -> Self {
        Self::with_initializer(T::default)
    }
}
impl<T> EnumerableThreadSpecific<T> {
    pub fn with_initializer<F: Fn() -> T + Send + Sync + 'static>(initializer: F) -> Self {
        Self { values: Mutex::new(HashMap::new()), initializer: Box::new(initializer) }
    }
    fn local_arc(&self) -> Arc<Mutex<T>> {
        let id = next_thread_id();
        let mut map = self.values.lock().unwrap_or_else(|e| e.into_inner());
        map.entry(id)
            .or_insert_with(|| Arc::new(Mutex::new((self.initializer)())))
            .clone()
    }
    /// This thread's value (created on first use).
    pub fn local(&self) -> LocalGuard<'_, T>
    where
        T: 'static,
    {
        // Leak-free guard: hold the Arc; lock per access via Deref is not
        // possible, so lock eagerly and keep both alive in the guard.
        let arc = self.local_arc();
        // SAFETY: the MutexGuard borrows `arc`, which the guard owns and
        // keeps alive; field order drops the guard before the Arc.
        let guard: MutexGuard<'static, T> =
            unsafe { std::mem::transmute(arc.lock().unwrap_or_else(|e| e.into_inner())) };
        LocalGuard { guard, _arc: arc, _marker: std::marker::PhantomData }
    }
    /// Snapshot of all created per-thread values (upstream begin/end).
    pub fn values(&self) -> Vec<Arc<Mutex<T>>> {
        self.values.lock().unwrap_or_else(|e| e.into_inner()).values().cloned().collect()
    }
    pub fn len(&self) -> usize {
        self.values.lock().unwrap_or_else(|e| e.into_inner()).len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

pub struct LocalGuard<'a, T: 'static> {
    guard: MutexGuard<'static, T>,
    _arc: Arc<Mutex<T>>,
    _marker: std::marker::PhantomData<&'a ()>,
}
impl<T: 'static> std::ops::Deref for LocalGuard<'_, T> {
    type Target = T;
    fn deref(&self) -> &T { &self.guard }
}
impl<T: 'static> std::ops::DerefMut for LocalGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T { &mut self.guard }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn per_thread() {
        let ets = EnumerableThreadSpecific::with_initializer(|| 10);
        *ets.local() += 1;
        assert_eq!(*ets.local(), 11);
        std::thread::scope(|s| {
            s.spawn(|| assert_eq!(*ets.local(), 10));
        });
        assert_eq!(ets.len(), 2);
    }
}
