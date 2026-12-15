// Rust port of upstream Blender file `source/blender/blenlib/intern/memory_cache_file_load.cc` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/memory_cache_file_load.cc";
pub const ORIGINAL_LINES: u32 = 147;
pub const STATUS: &str = "written-partial";

// File-mtime-aware cache loading (`memory_cache::get_loaded_base`):
// a `LoadFileKey` (paths + loader key) is cached; before lookup,
// file modification times are compared against a global stat map
// and entries referencing changed files are invalidated.
// Omitted: integration with the global `memory_cache` registry and
// `GenericKey` polymorphism — loader identity is a string key and
// values are `Arc<dyn Any>` downcast on retrieval.

use std::any::Any;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

/// Cache key (`LoadFileKey`): files plus loader identity.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LoadFileKey {
    pub file_paths: Vec<PathBuf>,
    pub loader_key: String,
}
impl LoadFileKey {
    pub fn file_paths(&self) -> &[PathBuf] {
        &self.file_paths
    }
    pub fn hash(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        // Fully qualified: the inherent `hash()` above shadows `Hash::hash`.
        Hash::hash(self, &mut h);
        h.finish()
    }
}

fn get_file_modification_time(path: &PathBuf) -> Option<i64> {
    let meta = std::fs::metadata(path).ok()?;
    let modified = meta.modified().ok()?;
    match modified.duration_since(std::time::UNIX_EPOCH) {
        Ok(d) => Some(d.as_secs() as i64),
        Err(e) => Some(-(e.duration().as_secs() as i64)),
    }
}

struct State {
    stat_map: HashMap<PathBuf, Option<i64>>,
    cache: HashMap<LoadFileKey, Arc<dyn Any + Send + Sync>>,
}
fn state() -> &'static Mutex<State> {
    static STATE: OnceLock<Mutex<State>> = OnceLock::new();
    STATE.get_or_init(|| {
        Mutex::new(State { stat_map: HashMap::new(), cache: HashMap::new() })
    })
}

/// `invalidate_outdated_caches_if_necessary`.
fn invalidate_outdated_caches_if_necessary(file_paths: &[PathBuf]) {
    // Stat before taking the lock, like upstream.
    let new_times: Vec<Option<i64>> =
        file_paths.iter().map(get_file_modification_time).collect();
    let mut st = state().lock().unwrap();
    let mut outdated: HashSet<PathBuf> = HashSet::new();
    for (path, new_time) in file_paths.iter().zip(new_times) {
        let old = st.stat_map.entry(path.clone()).or_insert(new_time);
        if *old != new_time {
            outdated.insert(path.clone());
            *old = new_time;
        }
    }
    if !outdated.is_empty() {
        st.cache.retain(|key, _| {
            !key.file_paths.iter().any(|p| outdated.contains(p))
        });
    }
}

/// `get_loaded_base(loader_key, file_paths, load_fn)`.
pub fn get_loaded_base<T: Send + Sync + 'static>(
    loader_key: &str,
    file_paths: &[PathBuf],
    load_fn: impl FnOnce() -> T,
) -> Arc<T> {
    invalidate_outdated_caches_if_necessary(file_paths);
    let key = LoadFileKey {
        file_paths: file_paths.to_vec(),
        loader_key: loader_key.to_owned(),
    };
    let mut st = state().lock().unwrap();
    if let Some(v) = st.cache.get(&key) {
        if let Ok(v) = Arc::clone(v).downcast::<T>() {
            return v;
        }
    }
    let value = Arc::new(load_fn());
    st.cache.insert(key, Arc::clone(&value) as Arc<dyn Any + Send + Sync>);
    value
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reloads_after_file_changes() {
        let path = std::env::temp_dir().join("blender-rust-memcache-test.txt");
        std::fs::write(&path, b"one").unwrap();
        let paths = vec![path.clone()];
        let a = get_loaded_base("loader-a", &paths, || std::fs::read_to_string(&path).unwrap());
        assert_eq!(&*a, "one");
        // Force a different mtime (seconds resolution upstream too).
        let later = std::time::SystemTime::now() + std::time::Duration::from_secs(5);
        let f = std::fs::OpenOptions::new().write(true).open(&path).unwrap();
        f.set_modified(later).unwrap();
        drop(f);
        std::fs::write(&path, b"two").unwrap();
        let f = std::fs::OpenOptions::new().write(true).open(&path).unwrap();
        f.set_modified(later).unwrap();
        drop(f);
        let b = get_loaded_base("loader-a", &paths, || std::fs::read_to_string(&path).unwrap());
        assert_eq!(&*b, "two");
        let _ = std::fs::remove_file(&path);
    }
}
