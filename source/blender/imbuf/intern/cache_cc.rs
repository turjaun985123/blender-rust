// Rust equivalent of upstream `source/blender/imbuf/intern/cache.cc` (Blender 7d892b4e), written from
// scratch; no upstream code copied. Self-contained: cross-module types are
// duplicated locally until module wiring/dedup.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/cache.cc";
pub const ORIGINAL_LINES: u32 = 616;
pub const STATUS: &str = "written-partial: global MEM_CacheLimiter modeled as per-cache byte limit with priority eviction; visual segment points computed on demand";

// ImBuf cache: keyed store with a memory limiter. Items carry priority
// data; when the limit is exceeded, lowest-priority destroyable items are
// evicted first. Dirty/persistent buffers are never destroyed by the
// limiter, and persistent buffers count as zero size.
use std::collections::HashMap;
use std::hash::Hash;

pub const IB_BITMAPDIRTY: i32 = 1 << 1;
pub const IB_PERSISTENT: i32 = 1 << 2;

#[derive(Clone, Debug)]
pub struct CachedImBuf {
    pub width: i32,
    pub height: i32,
    pub channels: i32,
    pub has_byte_data: bool,
    pub has_float_data: bool,
    pub userflags: i32,
    pub refcounter: i32,
}
impl CachedImBuf {
    pub fn size_in_memory(&self) -> usize {
        if self.userflags & IB_PERSISTENT != 0 { return 0; }
        let mut channel_size = 0usize;
        if self.has_byte_data { channel_size += 1; }
        if self.has_float_data { channel_size += 4; }
        256 + channel_size * (self.width.max(0) as usize)
            * (self.height.max(0) as usize) * self.channels.max(0) as usize
    }
    pub fn destroyable(&self) -> bool {
        self.userflags & (IB_BITMAPDIRTY | IB_PERSISTENT) == 0
    }
}

struct CacheItem {
    ibuf: Option<CachedImBuf>,
    priority_data: Option<i64>,
    added_empty: bool,
    last_touched: u64,
}
impl CacheItem {
    fn size(&self) -> usize {
        64 + self.ibuf.as_ref().map(|b| b.size_in_memory()).unwrap_or(0)
    }
    fn destroyable(&self) -> bool {
        match &self.ibuf { None => true, Some(b) => b.destroyable() }
    }
}

pub struct ImBufCache<K: Eq + Hash + Clone> {
    pub name: String,
    items: HashMap<K, CacheItem>,
    pub memory_limit: usize,
    last_userkey: Option<K>,
    clock: u64,
    // Visual-statistics segment cache.
    cached_proxy: i32,
    cached_render_flags: i32,
    cached_points: Option<Vec<i32>>,
    pub get_priority_data: Option<fn(&K) -> i64>,
    pub get_item_priority: Option<fn(Option<&K>, Option<i64>) -> i32>,
    pub get_key_data: Option<fn(&K) -> i32>,
}
impl<K: Eq + Hash + Clone> ImBufCache<K> {
    pub fn create(name: &str, memory_limit: usize) -> Self {
        Self { name: name.chars().take(63).collect(), items: HashMap::new(),
            memory_limit, last_userkey: None, clock: 0,
            cached_proxy: -1, cached_render_flags: 0, cached_points: None,
            get_priority_data: None, get_item_priority: None, get_key_data: None }
    }
    pub fn len(&self) -> usize { self.items.len() }
    pub fn is_empty(&self) -> bool { self.items.is_empty() }
    pub fn memory_in_use(&self) -> usize { self.items.values().map(|i| i.size()).sum() }

    fn priority_of(&self, item: &CacheItem, default_priority: i32) -> i32 {
        match self.get_item_priority {
            Some(f) => f(self.last_userkey.as_ref(), item.priority_data),
            None => default_priority,
        }
    }
    /// Remove entries whose buffer was destroyed by the limiter
    /// (empty placeholders are kept).
    fn check_unused_keys(&mut self) {
        self.items.retain(|_, item| item.added_empty || item.ibuf.is_some());
    }
    fn enforce_limits(&mut self, protected: &K) {
        // Evict lowest priority (then least recently touched) destroyable
        // items until within the limit. The just-inserted item is exempt:
        // upstream refs its limiter handle before enforce_limits and
        // unrefs after, and a ref'd handle cannot be destroyed.
        while self.memory_in_use() > self.memory_limit {
            let victim = self.items.iter()
                .filter(|(k, item)| *k != protected
                    && item.destroyable() && item.ibuf.is_some())
                .min_by_key(|(_, item)| (self.priority_of(item, 0), item.last_touched))
                .map(|(k, _)| k.clone());
            match victim {
                Some(key) => {
                    if let Some(item) = self.items.get_mut(&key) { item.ibuf = None; }
                    self.check_unused_keys();
                }
                None => break,
            }
        }
    }
    pub fn put(&mut self, userkey: K, ibuf: Option<CachedImBuf>) {
        self.clock += 1;
        let priority_data = self.get_priority_data.map(|f| f(&userkey));
        let added_empty = ibuf.is_none();
        let mut ibuf = ibuf;
        if let Some(b) = ibuf.as_mut() { b.refcounter += 1; }
        self.items.insert(userkey.clone(), CacheItem {
            ibuf, priority_data, added_empty, last_touched: self.clock });
        self.last_userkey = Some(userkey.clone());
        self.enforce_limits(&userkey);
        self.check_unused_keys();
        self.cached_points = None;
    }
    /// Put only when it fits within the memory limit.
    pub fn put_if_possible(&mut self, userkey: K, ibuf: Option<CachedImBuf>) -> bool {
        let elem_size = ibuf.as_ref().map(|b| b.size_in_memory()).unwrap_or(0);
        if self.memory_in_use() + elem_size <= self.memory_limit {
            self.put(userkey, ibuf);
            true
        } else { false }
    }
    pub fn remove(&mut self, userkey: &K) {
        self.items.remove(userkey);
        self.cached_points = None;
    }
    /// Returns (buffer clone with refcount bumped, is_cached_empty).
    pub fn get(&mut self, userkey: &K) -> (Option<CachedImBuf>, bool) {
        self.clock += 1;
        let clock = self.clock;
        match self.items.get_mut(userkey) {
            Some(item) => {
                item.last_touched = clock;
                let empty = item.added_empty;
                let out = item.ibuf.as_mut().map(|b| {
                    b.refcounter += 1;
                    b.clone()
                });
                let is_empty = empty && out.is_none();
                (out, is_empty)
            }
            None => (None, false),
        }
    }
    pub fn has_frame(&self, userkey: &K) -> bool { self.items.contains_key(userkey) }
    pub fn free(&mut self) {
        self.items.clear();
        self.cached_points = None;
        self.last_userkey = None;
    }
    /// Remove every item the callback accepts.
    pub fn cleanup<F: FnMut(Option<&CachedImBuf>, &K) -> bool>(&mut self, mut cb: F) {
        self.check_unused_keys();
        self.items.retain(|k, item| !cb(item.ibuf.as_ref(), k));
        self.cached_points = None;
    }
    /// Frame segments for visual statistics: sorted key-data values of
    /// cached frames, as (start, end) runs merged into a flat point list.
    pub fn get_cache_segments(&mut self, proxy: i32, render_flags: i32)
            -> Option<Vec<i32>> {
        let getdata = self.get_key_data?;
        if self.cached_proxy != proxy || self.cached_render_flags != render_flags {
            self.cached_points = None;
        }
        if self.cached_points.is_none() {
            let mut frames: Vec<i32> = self.items.iter()
                .filter(|(_, item)| item.ibuf.is_some())
                .map(|(k, _)| getdata(k)).collect();
            frames.sort_unstable();
            let mut points = Vec::new();
            for frame in frames {
                match points.last_mut() {
                    Some(end) if *end == frame - 1 => *end = frame,
                    _ => { points.push(frame); points.push(frame); }
                }
            }
            self.cached_points = Some(points);
            self.cached_proxy = proxy;
            self.cached_render_flags = render_flags;
        }
        self.cached_points.clone()
    }
    pub fn iter_keys(&self) -> Vec<K> { self.items.keys().cloned().collect() }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn buf(userflags: i32) -> CachedImBuf {
        CachedImBuf { width: 100, height: 100, channels: 4,
            has_byte_data: false, has_float_data: true, userflags, refcounter: 0 }
    }
    #[test] fn put_get_evict() {
        // Each 100x100 float RGBA buffer is ~160_320 bytes with item
        // overhead, so two fit in 400_000 but a third real one does not.
        let mut cache = ImBufCache::<i32>::create("test", 400_000);
        cache.put(1, Some(buf(0)));
        cache.put(2, Some(buf(0)));
        assert!(cache.has_frame(&1));
        let (got, empty) = cache.get(&1);
        assert!(got.is_some() && !empty);
        cache.put(3, None); // cached-empty placeholder
        let (got, empty) = cache.get(&3);
        assert!(got.is_none() && empty);
        // Third real buffer exceeds the limit: key 2 is the LRU victim
        // (key 1 was touched by get, key 4 is the protected insertion).
        cache.put(4, Some(buf(0)));
        assert!(cache.has_frame(&1) && cache.has_frame(&4));
        assert!(!cache.has_frame(&2));
        assert!(cache.memory_in_use() <= 400_000);
        cache.remove(&4);
        assert!(!cache.has_frame(&4));
    }
    #[test] fn persistent_never_evicted_and_segments() {
        let mut cache = ImBufCache::<i32>::create("test", 10);
        cache.get_key_data = Some(|k| *k);
        cache.put(5, Some(buf(IB_PERSISTENT)));
        cache.put(6, Some(buf(0)));
        cache.put(7, Some(buf(0)));
        assert!(cache.has_frame(&5));
        let points = cache.get_cache_segments(0, 0).unwrap();
        assert!(!points.is_empty());
        cache.cleanup(|_, k| *k == 6);
        assert!(!cache.has_frame(&6));
    }
}
