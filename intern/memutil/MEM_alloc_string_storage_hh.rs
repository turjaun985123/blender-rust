//! Conversion of upstream Blender file `intern/memutil/MEM_alloc_string_storage.hh`.
//!
//! Static storage for complex, non-static allocation-name strings passed to
//! guardedalloc: callers intern a formatted string once under some key and
//! thereafter hand guardedalloc the stable stored copy. Storage is
//! `thread_local`, partitioned by a string identifier, with one
//! key-type-specific map per identifier.
//!
//! Safe-Rust model: [`AllocStringStorage`] is the templated map (custom
//! hashers via the `S: BuildHasher` parameter, mirroring the `hashT`
//! template-template parameter). [`AllocStringStorageContainer`] holds one
//! type-erased storage per identifier (`std::any` in the original,
//! `Box<dyn Any>` here). Because a reference into thread-local storage
//! cannot escape its access closure in safe Rust, the free function
//! [`with_alloc_string_storage`] takes a closure instead of returning
//! `AllocStringStorage &` as `alloc_string_storage_get` does; the
//! container-level `ensure_storage` does return a real reference.

use std::any::Any;
use std::cell::RefCell;
use std::collections::hash_map::{Entry, RandomState};
use std::collections::HashMap;
use std::hash::{BuildHasher, Hash};

pub const ORIGINAL_PATH: &str = "intern/memutil/MEM_alloc_string_storage.hh";
pub const ORIGINAL_LINES: u32 = 118;
pub const STATUS: &str =
    "written-partial: reference-returning thread_local accessor modelled as closure access (borrow rules)";

/// Map from caller keys to interned allocation strings.
#[derive(Debug)]
pub struct AllocStringStorage<K, S = RandomState> {
    storage: HashMap<K, String, S>,
}

impl<K> Default for AllocStringStorage<K, RandomState> {
    fn default() -> Self {
        Self {
            storage: HashMap::new(),
        }
    }
}

impl<K, S> AllocStringStorage<K, S>
where
    K: Eq + Hash,
    S: BuildHasher,
{
    pub fn with_hasher(hasher: S) -> Self {
        Self {
            storage: HashMap::with_hasher(hasher),
        }
    }

    /// Whether `key` exists in the storage.
    pub fn contains(&self, key: &K) -> bool {
        self.storage.contains_key(key)
    }

    /// The stored allocation string for `key`, or `None` if absent
    /// (the `const char *` / `nullptr` pair of the original).
    pub fn find(&self, key: &K) -> Option<&str> {
        self.storage.get(key).map(String::as_str)
    }

    /// Insert `alloc_string` at `key` and return the stored string.
    ///
    /// The key must not already exist; the original asserts this in debug
    /// builds and silently overwrites in release builds, and so does this.
    pub fn insert(&mut self, key: K, alloc_string: String) -> &str {
        match self.storage.entry(key) {
            Entry::Vacant(entry) => entry.insert(alloc_string).as_str(),
            Entry::Occupied(mut entry) => {
                debug_assert!(false, "alloc string key already present");
                *entry.get_mut() = alloc_string;
                entry.into_mut().as_str()
            }
        }
    }

    /// Number of interned strings.
    pub fn len(&self) -> usize {
        self.storage.len()
    }

    pub fn is_empty(&self) -> bool {
        self.storage.is_empty()
    }
}

/// The main container for all allocation-string storages, one per
/// identifier (the `internal::AllocStringStorageContainer` class).
#[derive(Default)]
pub struct AllocStringStorageContainer {
    storage: HashMap<String, Box<dyn Any>>,
}

impl std::fmt::Debug for AllocStringStorageContainer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AllocStringStorageContainer")
            .field("identifiers", &self.storage.keys().collect::<Vec<_>>())
            .finish()
    }
}

impl AllocStringStorageContainer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether a storage exists for `storage_identifier`.
    pub fn contains(&self, storage_identifier: &str) -> bool {
        self.storage.contains_key(storage_identifier)
    }

    /// Create if necessary, and return the storage for
    /// `storage_identifier` with key type `K` and hasher `S`.
    ///
    /// # Panics
    /// If a storage already exists for the identifier but with different
    /// key/hasher types — the `std::any_cast` failure of the original.
    pub fn ensure_storage<K, S>(
        &mut self,
        storage_identifier: &str,
    ) -> &mut AllocStringStorage<K, S>
    where
        K: Eq + Hash + 'static,
        S: BuildHasher + Default + 'static,
    {
        let entry = self
            .storage
            .entry(storage_identifier.to_string())
            .or_insert_with(|| {
                Box::new(AllocStringStorage::<K, S>::with_hasher(S::default()))
                    as Box<dyn Any>
            });
        entry
            .downcast_mut::<AllocStringStorage<K, S>>()
            .expect("alloc string storage identifier reused with different key type")
    }

    /// Number of distinct storages (identifiers) created so far.
    pub fn len(&self) -> usize {
        self.storage.len()
    }

    pub fn is_empty(&self) -> bool {
        self.storage.is_empty()
    }
}

thread_local! {
    /// The thread-local container. In the original it is constructed via
    /// guardedalloc's leak-detection data so it is never reported as a
    /// leak; here `thread_local!` + `RefCell` gives the same lifetime
    /// (created on first use, dropped at thread exit).
    static STORAGE_CONTAINER: RefCell<AllocStringStorageContainer> =
        RefCell::new(AllocStringStorageContainer::new());
}

/// Access the thread-local container (`internal::ensure_storage_container`,
/// defined in the `.cc` file in the original; the closure form is the
/// safe-Rust equivalent of returning a reference to it).
pub fn with_storage_container<R>(f: impl FnOnce(&mut AllocStringStorageContainer) -> R) -> R {
    STORAGE_CONTAINER.with(|cell| f(&mut cell.borrow_mut()))
}

/// Access the storage for `storage_identifier`, creating it if needed
/// (`alloc_string_storage_get`). The storage is thread-local, so access is
/// thread-safe as long as it is not shared between threads by user code.
pub fn with_alloc_string_storage<K, S, R>(
    storage_identifier: &str,
    f: impl FnOnce(&mut AllocStringStorage<K, S>) -> R,
) -> R
where
    K: Eq + Hash + 'static,
    S: BuildHasher + Default + 'static,
{
    with_storage_container(|container| f(container.ensure_storage::<K, S>(storage_identifier)))
}

/// Convenience form with the default hasher, matching the common
/// `alloc_string_storage_get<Key, DefaultHash>` instantiation.
pub fn with_alloc_string_storage_default<K, R>(
    storage_identifier: &str,
    f: impl FnOnce(&mut AllocStringStorage<K, RandomState>) -> R,
) -> R
where
    K: Eq + Hash + 'static,
{
    with_alloc_string_storage::<K, RandomState, R>(storage_identifier, f)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::hash_map::DefaultHasher;
    use std::hash::BuildHasherDefault;

    #[test]
    fn storage_contains_find_insert() {
        let mut storage: AllocStringStorage<u32> = AllocStringStorage::default();
        assert!(storage.is_empty());
        assert!(!storage.contains(&7));
        assert_eq!(storage.find(&7), None);
        let stored = storage.insert(7, "image buffer 7".to_string()).to_string();
        assert_eq!(stored, "image buffer 7");
        assert!(storage.contains(&7));
        assert_eq!(storage.find(&7), Some("image buffer 7"));
        assert_eq!(storage.len(), 1);
    }

    #[test]
    fn custom_hasher_storage() {
        type FastBuild = BuildHasherDefault<DefaultHasher>;
        let mut storage: AllocStringStorage<String, FastBuild> =
            AllocStringStorage::with_hasher(FastBuild::default());
        storage.insert("key".to_string(), "alloc name".to_string());
        assert_eq!(storage.find(&"key".to_string()), Some("alloc name"));
    }

    #[test]
    fn container_partitions_by_identifier_and_type() {
        let mut container = AllocStringStorageContainer::new();
        assert!(container.is_empty());
        container
            .ensure_storage::<u32, RandomState>("images")
            .insert(1, "img".to_string());
        container
            .ensure_storage::<String, RandomState>("sounds")
            .insert("a".to_string(), "snd".to_string());
        assert_eq!(container.len(), 2);
        assert!(container.contains("images"));
        // Same identifier + same types returns the same storage.
        let again = container.ensure_storage::<u32, RandomState>("images");
        assert_eq!(again.find(&1), Some("img"));
    }

    #[test]
    #[should_panic(expected = "different key type")]
    fn container_rejects_type_change_for_identifier() {
        let mut container = AllocStringStorageContainer::new();
        container.ensure_storage::<u32, RandomState>("x");
        container.ensure_storage::<String, RandomState>("x");
    }

    #[test]
    fn thread_local_storage_roundtrip() {
        // Unique identifier: thread-local state persists across tests on
        // the same thread.
        let id = "mem1-test-thread-local";
        with_alloc_string_storage_default::<u64, _>(id, |storage| {
            if !storage.contains(&42) {
                storage.insert(42, "thread local alloc".to_string());
            }
        });
        let found = with_alloc_string_storage_default::<u64, _>(id, |storage| {
            storage.find(&42).map(str::to_string)
        });
        assert_eq!(found.as_deref(), Some("thread local alloc"));
    }
}
