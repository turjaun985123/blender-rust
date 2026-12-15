//! Rust equivalent of upstream `source/blender/imbuf/IMB_cache.hh` (Blender 7d892b4e), written from
//! scratch; no upstream code copied. Self-contained: cross-module types are
//! duplicated locally until module wiring/dedup.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/IMB_cache.hh";
pub const ORIGINAL_LINES: u32 = 67;
pub const STATUS: &str = "written-partial: declaration header modeled with a working in-memory cache; void* userkeys become a generic key type, priority_data an opaque i64, and the global memory limiter lives in intern/cache.cc";

//! Cache system for movie data: stores `ImBuf`s only, providing a unified
//! cache for movie clips, the sequencer and other movie-related areas.
//! This header-equivalent declares the callback types and the cache API;
//! a self-contained in-memory implementation backs the declarations so the
//! semantics (cached-empty placeholders, cleanup, frame segments,
//! iteration) are executable and testable.

use std::collections::HashMap;
use std::hash::Hash;
use std::sync::atomic::{AtomicBool, Ordering};

/// Minimal local stand-in for `ImBuf` (full type: `IMB_imbuf_types.hh`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImBuf {
    pub width: i32,
    pub height: i32,
    pub channels: i32,
    pub userflags: i32,
    pub refcounter: i32,
}
impl ImBuf {
    pub fn new(width: i32, height: i32, channels: i32) -> Self {
        Self { width, height, channels, userflags: 0, refcounter: 0 }
    }
}

/// Key data extracted from a user key by the get-data callback.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImBufCacheKeyData {
    pub framenr: i32,
    pub proxy: i32,
    pub render_flags: i32,
}

/// `ImBufCacheGetKeyDataFP`: frame/proxy/render-flags for a user key.
pub type ImBufCacheGetKeyDataFn<K> = fn(&K) -> ImBufCacheKeyData;
/// `ImBufCacheGetPriorityDataFP`: opaque priority data for a user key.
pub type ImBufCacheGetPriorityDataFn<K> = fn(&K) -> i64;
/// `ImBufCacheGetItemPriorityFP`: priority of an item given the last
/// accessed user key and the item's priority data (higher = keep longer).
pub type ImBufCacheGetItemPriorityFn<K> = fn(Option<&K>, Option<i64>) -> i32;
/// `ImBufCachePriorityDeleterFP`: releases priority data; a no-op for the
/// opaque `i64` model, kept for API parity.
pub type ImBufCachePriorityDeleterFn = fn(i64);
/// Cleanup predicate: return `true` to drop the item.
pub type ImBufCacheCleanupFn<K> = fn(Option<&ImBuf>, &K) -> bool;

struct CacheItem {
    ibuf: Option<ImBuf>,
    priority_data: Option<i64>,
    /// Inserted as an explicitly empty entry ("known missing frame").
    added_empty: bool,
}

/// Opaque cache handle. `keysize` records the upstream fixed user-key size
/// in bytes (informational here; keys are typed).
pub struct ImBufCache<K: Eq + Hash + Clone> {
    pub name: String,
    pub keysize: i32,
    items: HashMap<K, CacheItem>,
    last_userkey: Option<K>,
    get_key_data: Option<ImBufCacheGetKeyDataFn<K>>,
    get_priority_data: Option<ImBufCacheGetPriorityDataFn<K>>,
    get_item_priority: Option<ImBufCacheGetItemPriorityFn<K>>,
    priority_deleter: Option<ImBufCachePriorityDeleterFn>,
}

static CACHE_INITIALIZED: AtomicBool = AtomicBool::new(false);

/// `IMB_cache_init`: bring up the global cache system.
pub fn imb_cache_init() { CACHE_INITIALIZED.store(true, Ordering::SeqCst); }
/// `IMB_cache_destruct`: tear the global cache system down.
pub fn imb_cache_destruct() { CACHE_INITIALIZED.store(false, Ordering::SeqCst); }
pub fn imb_cache_is_initialized() -> bool { CACHE_INITIALIZED.load(Ordering::SeqCst) }

/// `IMB_cache_create`: hash/equality come from `K: Hash + Eq` in place of
/// the upstream `GHashHashFP`/`GHashCmpFP` pair.
pub fn imb_cache_create<K: Eq + Hash + Clone>(name: &str, keysize: i32) -> ImBufCache<K> {
    ImBufCache {
        name: name.to_string(), keysize, items: HashMap::new(), last_userkey: None,
        get_key_data: None, get_priority_data: None,
        get_item_priority: None, priority_deleter: None,
    }
}

pub fn imb_cache_set_getdata_callback<K: Eq + Hash + Clone>(
    cache: &mut ImBufCache<K>, getdatafp: ImBufCacheGetKeyDataFn<K>,
) {
    cache.get_key_data = Some(getdatafp);
}

pub fn imb_cache_set_priority_callback<K: Eq + Hash + Clone>(
    cache: &mut ImBufCache<K>,
    getprioritydatafp: ImBufCacheGetPriorityDataFn<K>,
    getitempriorityfp: ImBufCacheGetItemPriorityFn<K>,
    prioritydeleterfp: ImBufCachePriorityDeleterFn,
) {
    cache.get_priority_data = Some(getprioritydatafp);
    cache.get_item_priority = Some(getitempriorityfp);
    cache.priority_deleter = Some(prioritydeleterfp);
}

impl<K: Eq + Hash + Clone> ImBufCache<K> {
    pub fn len(&self) -> usize { self.items.len() }
    pub fn is_empty(&self) -> bool { self.items.is_empty() }

    fn release_priority(&self, item: &CacheItem) {
        if let (Some(deleter), Some(data)) = (self.priority_deleter, item.priority_data) {
            deleter(data);
        }
    }

    /// Priority of the item stored under `userkey`, if callbacks are set.
    pub fn item_priority(&self, userkey: &K) -> Option<i32> {
        let item = self.items.get(userkey)?;
        self.get_item_priority.map(|f| f(self.last_userkey.as_ref(), item.priority_data))
    }
}

/// `IMB_cache_put`: store `ibuf` under `userkey` (`None` records a
/// cached-empty entry). Replacing an entry releases its priority data.
pub fn imb_cache_put<K: Eq + Hash + Clone>(
    cache: &mut ImBufCache<K>, userkey: K, ibuf: Option<ImBuf>,
) {
    let priority_data = cache.get_priority_data.map(|f| f(&userkey));
    let added_empty = ibuf.is_none();
    let mut ibuf = ibuf;
    if let Some(buf) = ibuf.as_mut() { buf.refcounter += 1; }
    if let Some(old) = cache.items.insert(
        userkey.clone(), CacheItem { ibuf, priority_data, added_empty },
    ) {
        cache.release_priority(&old);
    }
    cache.last_userkey = Some(userkey);
}

/// `IMB_cache_put_if_possible`: like `put`, but refuses (returns `false`)
/// when the global cache system is not initialized; the memory-limit
/// refusal lives with the limiter in `intern/cache.cc`.
pub fn imb_cache_put_if_possible<K: Eq + Hash + Clone>(
    cache: &mut ImBufCache<K>, userkey: K, ibuf: Option<ImBuf>,
) -> bool {
    if !imb_cache_is_initialized() { return false; }
    imb_cache_put(cache, userkey, ibuf);
    true
}

/// `IMB_cache_get`: returns the buffer (refcount bumped) and whether the
/// entry is a cached-empty placeholder.
pub fn imb_cache_get<K: Eq + Hash + Clone>(
    cache: &mut ImBufCache<K>, userkey: &K,
) -> (Option<ImBuf>, bool) {
    cache.last_userkey = Some(userkey.clone());
    match cache.items.get_mut(userkey) {
        Some(item) => {
            let out = item.ibuf.as_mut().map(|buf| {
                buf.refcounter += 1;
                buf.clone()
            });
            let is_cached_empty = item.added_empty && out.is_none();
            (out, is_cached_empty)
        }
        None => (None, false),
    }
}

pub fn imb_cache_remove<K: Eq + Hash + Clone>(cache: &mut ImBufCache<K>, userkey: &K) {
    if let Some(item) = cache.items.remove(userkey) {
        cache.release_priority(&item);
    }
}

pub fn imb_cache_has_frame<K: Eq + Hash + Clone>(cache: &ImBufCache<K>, userkey: &K) -> bool {
    cache.items.contains_key(userkey)
}

/// `IMB_cache_free`: drop every entry, releasing priority data.
pub fn imb_cache_free<K: Eq + Hash + Clone>(cache: &mut ImBufCache<K>) {
    for item in cache.items.values() { cache.release_priority(item); }
    cache.items.clear();
    cache.last_userkey = None;
}

/// `IMB_cache_cleanup`: remove every item the callback accepts.
pub fn imb_cache_cleanup<K: Eq + Hash + Clone>(
    cache: &mut ImBufCache<K>, cleanup_check_cb: ImBufCacheCleanupFn<K>,
) {
    let doomed: Vec<K> = cache.items.iter()
        .filter(|(key, item)| cleanup_check_cb(item.ibuf.as_ref(), key))
        .map(|(key, _)| key.clone())
        .collect();
    for key in &doomed { imb_cache_remove(cache, key); }
}

/// `IMB_cache_get_cache_segments`: segments of cached frames for the given
/// proxy/render-flags, as flat `[start, end, start, end, ..]` points.
/// Useful for debugging cache policies. Empty without a get-data callback.
pub fn imb_cache_get_cache_segments<K: Eq + Hash + Clone>(
    cache: &ImBufCache<K>, proxy: i32, render_flags: i32,
) -> Vec<i32> {
    let Some(getdata) = cache.get_key_data else { return Vec::new() };
    let mut frames: Vec<i32> = cache.items.keys()
        .map(|key| getdata(key))
        .filter(|data| data.proxy == proxy && data.render_flags == render_flags)
        .map(|data| data.framenr)
        .collect();
    frames.sort_unstable();
    frames.dedup();
    let mut points = Vec::new();
    for frame in frames {
        match points.last_mut() {
            Some(end) if *end == frame - 1 => *end = frame,
            _ => { points.push(frame); points.push(frame); }
        }
    }
    points
}

/// Snapshot iterator over a cache (`ImBufCacheIter`): entries are cloned at
/// creation, so stepping never borrows the cache.
pub struct ImBufCacheIter<K> {
    entries: Vec<(K, Option<ImBuf>)>,
    index: usize,
}

/// `IMB_cacheIter_new` (`[[nodiscard]]` upstream).
#[must_use]
pub fn imb_cache_iter_new<K: Eq + Hash + Clone>(cache: &ImBufCache<K>) -> ImBufCacheIter<K> {
    ImBufCacheIter {
        entries: cache.items.iter().map(|(k, item)| (k.clone(), item.ibuf.clone())).collect(),
        index: 0,
    }
}

/// `IMB_cacheIter_free`: dropping the iterator is the free.
pub fn imb_cache_iter_free<K>(iter: ImBufCacheIter<K>) { drop(iter); }

pub fn imb_cache_iter_done<K>(iter: &ImBufCacheIter<K>) -> bool {
    iter.index >= iter.entries.len()
}

pub fn imb_cache_iter_step<K>(iter: &mut ImBufCacheIter<K>) {
    if !imb_cache_iter_done(iter) { iter.index += 1; }
}

pub fn imb_cache_iter_get_imbuf<K>(iter: &ImBufCacheIter<K>) -> Option<&ImBuf> {
    iter.entries.get(iter.index).and_then(|(_, ibuf)| ibuf.as_ref())
}

pub fn imb_cache_iter_get_userkey<K>(iter: &ImBufCacheIter<K>) -> Option<&K> {
    iter.entries.get(iter.index).map(|(key, _)| key)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key_data(key: &i32) -> ImBufCacheKeyData {
        ImBufCacheKeyData { framenr: *key, proxy: 0, render_flags: 0 }
    }

    #[test]
    fn put_get_remove_and_empty() {
        imb_cache_init();
        let mut cache = imb_cache_create::<i32>("movie", 4);
        assert!(imb_cache_put_if_possible(&mut cache, 1, Some(ImBuf::new(8, 8, 4))));
        imb_cache_put(&mut cache, 2, None);
        assert!(imb_cache_has_frame(&cache, &1) && imb_cache_has_frame(&cache, &2));
        let (buf, empty) = imb_cache_get(&mut cache, &1);
        assert_eq!(buf.map(|b| b.refcounter), Some(2)); // put + get
        assert!(!empty);
        let (buf, empty) = imb_cache_get(&mut cache, &2);
        assert!(buf.is_none() && empty);
        let (buf, empty) = imb_cache_get(&mut cache, &99);
        assert!(buf.is_none() && !empty);
        imb_cache_remove(&mut cache, &1);
        assert!(!imb_cache_has_frame(&cache, &1));
        imb_cache_free(&mut cache);
        assert!(cache.is_empty());
        imb_cache_destruct();
        assert!(!imb_cache_put_if_possible(&mut cache, 3, None));
    }

    #[test]
    fn segments_cleanup_priority_and_iter() {
        let mut cache = imb_cache_create::<i32>("seq", 4);
        imb_cache_set_getdata_callback(&mut cache, key_data);
        imb_cache_set_priority_callback(&mut cache, |k| *k as i64,
            |_last, data| data.unwrap_or(0) as i32, |_data| {});
        for frame in [1, 2, 3, 7, 8, 20] {
            imb_cache_put(&mut cache, frame, Some(ImBuf::new(4, 4, 4)));
        }
        assert_eq!(imb_cache_get_cache_segments(&cache, 0, 0), [1, 3, 7, 8, 20, 20]);
        assert!(imb_cache_get_cache_segments(&cache, 1, 0).is_empty());
        assert_eq!(cache.item_priority(&8), Some(8));
        imb_cache_cleanup(&mut cache, |_ibuf, key| *key > 8);
        assert_eq!(cache.len(), 5);
        let mut iter = imb_cache_iter_new(&cache);
        let mut seen = Vec::new();
        while !imb_cache_iter_done(&iter) {
            seen.push(*imb_cache_iter_get_userkey(&iter).unwrap());
            assert!(imb_cache_iter_get_imbuf(&iter).is_some());
            imb_cache_iter_step(&mut iter);
        }
        seen.sort_unstable();
        assert_eq!(seen, [1, 2, 3, 7, 8]);
        assert!(imb_cache_iter_get_userkey(&iter).is_none());
        imb_cache_iter_free(iter);
    }
}
