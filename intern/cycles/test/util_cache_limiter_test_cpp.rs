//! Rust port of upstream Blender file `intern/cycles/test/util_cache_limiter_test.cpp` (Cycles test).
//! Self-contained: the code under test is a local stand-in, cases mirror upstream.
pub const ORIGINAL_PATH: &str = "intern/cycles/test/util_cache_limiter_test.cpp";
pub const ORIGINAL_LINES: u32 = 130;
pub const STATUS: &str = "written";

//! CacheLimiter basic/eviction/guarded/concurrent cases. The limiter
//! stand-in matches util/cache_limiter.h semantics (LRU, guard pinning).
use std::collections::VecDeque;
use std::sync::{Arc, Mutex, Weak};
struct Internal<T> { resource: Mutex<Option<T>>, guard_count: Mutex<i32> }
pub struct CacheLimiter<T> { max_items: usize, lru: Mutex<VecDeque<Weak<Internal<T>>>> }
pub struct CacheHandle<T> { internal: Mutex<Option<Arc<Internal<T>>>> }
pub struct CacheHandleGuard<T> { internal: Arc<Internal<T>>, limiter: Arc<CacheLimiter<T>> }
impl<T> CacheLimiter<T> {
    pub fn new(max_items: usize) -> Arc<Self> {
        Arc::new(Self { max_items, lru: Mutex::new(VecDeque::new()) })
    }
    fn register(self: &Arc<Self>, handle: &Arc<Internal<T>>) {
        let mut evicted = Vec::new();
        {
            let mut lru = self.lru.lock().unwrap();
            *handle.guard_count.lock().unwrap() += 1;
            lru.retain(|w| w.upgrade().map_or(false, |a| !Arc::ptr_eq(&a, handle)));
            lru.push_front(Arc::downgrade(handle));
            while lru.len() > self.max_items {
                let pos = lru.iter().rposition(|w| w.upgrade()
                    .map_or(true, |a| *a.guard_count.lock().unwrap() <= 0));
                let Some(pos) = pos else { break };
                if let Some(v) = lru.remove(pos).unwrap().upgrade() {
                    if let Some(r) = v.resource.lock().unwrap().take() { evicted.push(r); }
                }
            }
        }
        drop(evicted);
    }
}
impl<T> CacheHandle<T> {
    pub fn new() -> Self { Self { internal: Mutex::new(None) } }
    pub fn acquire<F: FnOnce() -> T>(&self, limiter: &Arc<CacheLimiter<T>>, creator: F)
        -> CacheHandleGuard<T> {
        let internal = self.internal.lock().unwrap()
            .get_or_insert_with(|| Arc::new(Internal {
                resource: Mutex::new(None), guard_count: Mutex::new(0) })).clone();
        limiter.register(&internal);
        {
            let mut res = internal.resource.lock().unwrap();
            if res.is_none() { *res = Some(creator()); }
        }
        CacheHandleGuard { internal, limiter: limiter.clone() }
    }
}
impl<T> CacheHandleGuard<T> {
    pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        f(self.internal.resource.lock().unwrap().as_ref().unwrap())
    }
    pub fn is_some(&self) -> bool { self.internal.resource.lock().unwrap().is_some() }
}
impl<T> Drop for CacheHandleGuard<T> {
    fn drop(&mut self) { *self.internal.guard_count.lock().unwrap() -= 1; }
}
#[derive(Debug)]
pub struct TestResource { pub value: i32 }
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicI32, Ordering};
    #[test] fn basic() {
        let limiter = CacheLimiter::new(2);
        let h = CacheHandle::new();
        assert_eq!(h.acquire(&limiter, || TestResource { value: 1 }).with(|r| r.value), 1);
        let mut created = false;
        let g = h.acquire(&limiter, || { created = true; TestResource { value: 2 } });
        assert_eq!(g.with(|r| r.value), 1);
        assert!(!created);
    }
    #[test] fn eviction() {
        let limiter = CacheLimiter::new(1);
        let (h1, h2) = (CacheHandle::new(), CacheHandle::new());
        assert_eq!(h1.acquire(&limiter, || TestResource { value: 1 }).with(|r| r.value), 1);
        let mut created = false;
        assert_eq!(h2.acquire(&limiter, || { created = true; TestResource { value: 2 } })
            .with(|r| r.value), 2);
        assert!(created);
        let mut created = false;
        assert_eq!(h1.acquire(&limiter, || { created = true; TestResource { value: 1 } })
            .with(|r| r.value), 1);
        assert!(created);
    }
    #[test] fn no_eviction_when_used() {
        let limiter = CacheLimiter::new(1);
        let (h1, h2) = (CacheHandle::new(), CacheHandle::new());
        let g1 = h1.acquire(&limiter, || TestResource { value: 1 });
        assert_eq!(h2.acquire(&limiter, || TestResource { value: 2 }).with(|r| r.value), 2);
        assert_eq!(g1.with(|r| r.value), 1);
    }
    #[test] fn concurrent_eviction() {
        let limiter = CacheLimiter::new(1);
        let handles: Arc<Vec<CacheHandle<TestResource>>> =
            Arc::new((0..4).map(|_| CacheHandle::new()).collect());
        let failed = Arc::new(AtomicI32::new(0));
        let threads: Vec<_> = (0..8).map(|t| {
            let (limiter, handles, failed) = (limiter.clone(), handles.clone(), failed.clone());
            std::thread::spawn(move || {
                for i in 0..1000 {
                    let index = (t + i) % 4;
                    let g = handles[index].acquire(&limiter,
                        || TestResource { value: index as i32 });
                    if !g.is_some() || g.with(|r| r.value) != index as i32 {
                        failed.fetch_add(1, Ordering::Relaxed);
                    }
                }
            })
        }).collect();
        for th in threads { th.join().unwrap(); }
        assert_eq!(failed.load(Ordering::Relaxed), 0);
    }
}
