//! Rust port of upstream Blender file `intern/cycles/util/cache_limiter.h` (Cycles).
//! Self-contained: cross-file dependencies are local stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/cache_limiter.h";
pub const ORIGINAL_LINES: u32 = 208;
pub const STATUS: &str = "written";

//! LRU cache limiter: handles hold resources, guards pin them, and the
//! limiter evicts least-recently-used unguarded resources past the cap.
use std::collections::VecDeque;
use std::sync::{Arc, Mutex, Weak};
struct Internal<T> {
    resource: Mutex<Option<T>>,
    guard_count: Mutex<i32>,
}
pub struct CacheLimiter<T> {
    max_items: usize,
    // Front is most recently used; weak refs so dead handles drop out.
    lru: Mutex<VecDeque<Weak<Internal<T>>>>,
}
pub struct CacheHandle<T> { internal: Mutex<Option<Arc<Internal<T>>>> }
pub struct CacheHandleGuard<T> {
    internal: Arc<Internal<T>>,
    limiter: Arc<CacheLimiter<T>>,
}
impl<T> CacheLimiter<T> {
    pub fn new(max_items: usize) -> Arc<Self> {
        Arc::new(Self { max_items, lru: Mutex::new(VecDeque::new()) })
    }
    fn register_and_add_guard(self: &Arc<Self>, handle: &Arc<Internal<T>>) {
        let mut evicted: Vec<T> = Vec::new();
        {
            let mut lru = self.lru.lock().unwrap();
            *handle.guard_count.lock().unwrap() += 1;
            lru.retain(|w| w.upgrade().map_or(false, |a| !Arc::ptr_eq(&a, handle)));
            lru.push_front(Arc::downgrade(handle));
            while lru.len() > self.max_items {
                // From the back, find an entry with no users.
                let pos = lru.iter().rposition(|w| {
                    w.upgrade().map_or(true, |a| *a.guard_count.lock().unwrap() <= 0)
                });
                let Some(pos) = pos else { break };
                let victim = lru.remove(pos).unwrap();
                if let Some(v) = victim.upgrade() {
                    if let Some(r) = v.resource.lock().unwrap().take() { evicted.push(r); }
                }
            }
        }
        drop(evicted); // delete outside the lock, as upstream
    }
    fn remove_guard(&self, handle: &Internal<T>) {
        *handle.guard_count.lock().unwrap() -= 1;
    }
    fn unregister(&self, handle: &Arc<Internal<T>>) {
        self.lru.lock().unwrap()
            .retain(|w| w.upgrade().map_or(false, |a| !Arc::ptr_eq(&a, handle)));
    }
}
impl<T> Default for CacheHandle<T> { fn default() -> Self { Self::new() } }
impl<T> CacheHandle<T> {
    pub fn new() -> Self { Self { internal: Mutex::new(None) } }
    pub fn acquire<F: FnOnce() -> T>(&self, limiter: &Arc<CacheLimiter<T>>, creator: F)
        -> CacheHandleGuard<T>
    {
        let internal = {
            let mut slot = self.internal.lock().unwrap();
            slot.get_or_insert_with(|| Arc::new(Internal {
                resource: Mutex::new(None), guard_count: Mutex::new(0),
            })).clone()
        };
        limiter.register_and_add_guard(&internal);
        {
            let mut res = internal.resource.lock().unwrap();
            if res.is_none() { *res = Some(creator()); }
        }
        CacheHandleGuard { internal, limiter: limiter.clone() }
    }
    /// Drop the cached resource and unregister (handle destruction upstream).
    pub fn reset(&self, limiter: &Arc<CacheLimiter<T>>) {
        if let Some(internal) = self.internal.lock().unwrap().take() {
            limiter.unregister(&internal);
            internal.resource.lock().unwrap().take();
        }
    }
}
impl<T> CacheHandleGuard<T> {
    pub fn get(&self) -> std::sync::MutexGuard<'_, Option<T>> {
        self.internal.resource.lock().unwrap()
    }
    pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        f(self.internal.resource.lock().unwrap().as_ref().expect("resource present"))
    }
}
impl<T> Drop for CacheHandleGuard<T> {
    fn drop(&mut self) { self.limiter.remove_guard(&self.internal); }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn eviction() {
        let limiter = CacheLimiter::new(1);
        let h1 = CacheHandle::new();
        let h2 = CacheHandle::new();
        assert_eq!(h1.acquire(&limiter, || 1).with(|v| *v), 1);
        assert_eq!(h2.acquire(&limiter, || 2).with(|v| *v), 2);
        let mut created = false;
        let g = h1.acquire(&limiter, || { created = true; 1 });
        assert!(created);
        assert_eq!(g.with(|v| *v), 1);
    }
    #[test] fn guarded_not_evicted() {
        let limiter = CacheLimiter::new(1);
        let h1 = CacheHandle::new();
        let h2 = CacheHandle::new();
        let g1 = h1.acquire(&limiter, || 1);
        assert_eq!(h2.acquire(&limiter, || 2).with(|v| *v), 2);
        assert_eq!(g1.with(|v| *v), 1);
    }
}
