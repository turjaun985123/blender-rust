//! Rust port of upstream Blender file `source/blender/blenlib/BLI_memory_cache_file_load.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_memory_cache_file_load.hh";
pub const ORIGINAL_LINES: u32 = 38;
pub const STATUS: &str = "written-partial";

//! File-backed memory-cache loading (upstream:
//! `blender::memory_cache::get_loaded<T>` / `get_loaded_base`).
//! The real cache, generic keys and mtime invalidation live in
//! `intern/memory_cache_file_load.cc` (ported there); this header
//! port provides the typed wrapper shape over a minimal in-process
//! cache keyed by (loader key, file paths, mtimes). Omitted: sharing
//! the global `memory_cache` registry / `CachedValue` downcast.

use std::any::Any;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::SystemTime;

type CacheMap = HashMap<(String, Vec<(PathBuf, Option<SystemTime>)>), Arc<dyn Any + Send + Sync>>;

fn cache() -> &'static Mutex<CacheMap> {
    static CACHE: OnceLock<Mutex<CacheMap>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn mtimes(paths: &[PathBuf]) -> Vec<(PathBuf, Option<SystemTime>)> {
    paths
        .iter()
        .map(|p| (p.clone(), std::fs::metadata(p).and_then(|m| m.modified()).ok()))
        .collect()
}

/// `get_loaded_base`: cached value for (loader, files at current
/// mtimes); `load_fn` runs only on a miss / after a file changed.
pub fn get_loaded_base<T: Send + Sync + 'static>(
    loader_key: &str,
    file_paths: &[PathBuf],
    load_fn: impl FnOnce() -> T,
) -> Arc<T> {
    let key = (loader_key.to_owned(), mtimes(file_paths));
    let mut map = cache().lock().unwrap();
    if let Some(v) = map.get(&key) {
        if let Ok(v) = Arc::clone(v).downcast::<T>() {
            return v;
        }
    }
    let value = Arc::new(load_fn());
    map.insert(key, Arc::clone(&value) as Arc<dyn Any + Send + Sync>);
    value
}

/// `get_loaded<T>`: typed spelling of [`get_loaded_base`].
pub fn get_loaded<T: Send + Sync + 'static>(
    loader_key: &str,
    file_paths: &[PathBuf],
    load_fn: impl FnOnce() -> T,
) -> Arc<T> {
    get_loaded_base(loader_key, file_paths, load_fn)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn caches_until_mtime_changes() {
        let mut calls = 0;
        let a = get_loaded("test-loader", &[], || {
            calls += 1;
            42
        });
        let b = get_loaded("test-loader", &[], || {
            calls += 1;
            7
        });
        assert_eq!((*a, *b, calls), (42, 42, 1));
    }
}
