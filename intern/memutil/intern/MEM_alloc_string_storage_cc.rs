//! Conversion of upstream Blender file `intern/memutil/intern/MEM_alloc_string_storage.cc`.
//!
//! The single definition in this translation unit:
//! `internal::ensure_storage_container()` returns the thread-local
//! allocation-string storage container, constructed through guardedalloc's
//! leak-detection data (`MEM_construct_leak_detection_data`) so the
//! intentionally never-freed container is not reported as a memory leak.
//!
//! Safe-Rust model: the container type is duplicated here in miniature
//! (each converted file is self-contained), held in a `thread_local!`
//! `RefCell`, and accessed through a closure — a reference into
//! thread-local storage cannot escape in safe Rust. Construction is
//! lazy on first access, matching the function-local static. The
//! leak-detection construction has no equivalent need: thread-local
//! storage is dropped at thread exit and never counted as a leak.

use std::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::Hash;

pub const ORIGINAL_PATH: &str = "intern/memutil/intern/MEM_alloc_string_storage.cc";
pub const ORIGINAL_LINES: u32 = 21;
pub const STATUS: &str =
    "written-partial: reference-returning thread_local accessor modelled as closure access; leak-detection construction has no safe-Rust equivalent";

/// Miniature of the header's `AllocStringStorage`: key -> interned string.
#[derive(Debug, Default)]
pub struct AllocStringStorage<K> {
    storage: HashMap<K, String>,
}

impl<K: Eq + Hash> AllocStringStorage<K> {
    pub fn contains(&self, key: &K) -> bool {
        self.storage.contains_key(key)
    }

    pub fn find(&self, key: &K) -> Option<&str> {
        self.storage.get(key).map(String::as_str)
    }

    /// Insert and return the stored string; key must be new (asserted in
    /// debug builds, overwritten in release, as in the header).
    pub fn insert(&mut self, key: K, alloc_string: String) -> &str {
        debug_assert!(!self.storage.contains_key(&key));
        match self.storage.entry(key) {
            std::collections::hash_map::Entry::Vacant(entry) => {
                entry.insert(alloc_string).as_str()
            }
            std::collections::hash_map::Entry::Occupied(mut entry) => {
                *entry.get_mut() = alloc_string;
                entry.into_mut().as_str()
            }
        }
    }
}

/// Miniature of `internal::AllocStringStorageContainer`: one type-erased
/// storage per identifier.
#[derive(Default)]
pub struct AllocStringStorageContainer {
    storage: HashMap<String, Box<dyn Any>>,
}

impl AllocStringStorageContainer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Create if necessary, and return the storage for the identifier.
    ///
    /// # Panics
    /// If the identifier was already created with a different key type
    /// (the original's `std::any_cast` failure).
    pub fn ensure_storage<K: Eq + Hash + 'static>(
        &mut self,
        storage_identifier: &str,
    ) -> &mut AllocStringStorage<K> {
        self.storage
            .entry(storage_identifier.to_string())
            .or_insert_with(|| Box::new(AllocStringStorage::<K>::default()) as Box<dyn Any>)
            .downcast_mut::<AllocStringStorage<K>>()
            .expect("alloc string storage identifier reused with different key type")
    }

    pub fn len(&self) -> usize {
        self.storage.len()
    }

    pub fn is_empty(&self) -> bool {
        self.storage.is_empty()
    }
}

thread_local! {
    /// The container itself: created on first use on each thread, like the
    /// function-local `static thread_local` in the original.
    static STORAGE_CONTAINER: RefCell<AllocStringStorageContainer> =
        RefCell::new(AllocStringStorageContainer::new());
}

/// Ensure the thread-local container exists and access it
/// (`ensure_storage_container`). Every call on the same thread sees the
/// same container; different threads have independent containers.
pub fn ensure_storage_container<R>(f: impl FnOnce(&mut AllocStringStorageContainer) -> R) -> R {
    STORAGE_CONTAINER.with(|cell| f(&mut cell.borrow_mut()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn container_is_stable_across_calls() {
        let id = "mem1-cc-stable";
        ensure_storage_container(|container| {
            let storage = container.ensure_storage::<u32>(id);
            if !storage.contains(&1) {
                storage.insert(1, "first".to_string());
            }
        });
        let found = ensure_storage_container(|container| {
            container
                .ensure_storage::<u32>(id)
                .find(&1)
                .map(str::to_string)
        });
        assert_eq!(found.as_deref(), Some("first"));
    }

    #[test]
    fn container_is_thread_local() {
        let id = "mem1-cc-thread-local";
        ensure_storage_container(|container| {
            let storage = container.ensure_storage::<u32>(id);
            if !storage.contains(&9) {
                storage.insert(9, "main thread".to_string());
            }
        });
        // A fresh thread starts with an empty container.
        let other = std::thread::spawn(move || {
            ensure_storage_container(|container| {
                container.ensure_storage::<u32>(id).find(&9).is_none()
            })
        })
        .join()
        .expect("worker thread");
        assert!(other);
    }
}
