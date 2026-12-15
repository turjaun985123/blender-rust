//! Conversion of upstream Blender file `intern/memutil/MEM_RefCountedC-Api.h`.
//!
//! C access to reference-counted shared objects: an opaque object pointer
//! type and three functions to query, increment, and decrement the count.
//! Decrementing to zero destroys the object. The implementation lives in
//! `intern/MEM_RefCountedC-Api.cpp` and is null-tolerant (a null pointer
//! yields 0 from every function).
//!
//! Safe-Rust model: the opaque pointer is an id newtype, `None` plays the
//! role of the null pointer, and the declared functions form the
//! [`RefCountedCApi`] trait. A small in-memory registry stand-in
//! ([`RefCountedRegistry`]) shows the declared surface working end to end;
//! the `.cpp` conversion carries the faithful implementation.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "intern/memutil/MEM_RefCountedC-Api.h";
pub const ORIGINAL_LINES: u32 = 49;
pub const STATUS: &str = "written";

/// Pointer to a private object (`MEM_TObjectPtr`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MemTObjectPtr(pub u64);

/// Pointer to a shared, reference-counted object
/// (`MEM_TRefCountedObjectPtr`); an alias of the private-object pointer in
/// the original, kept as a distinct alias here.
pub type MemTRefCountedObjectPtr = MemTObjectPtr;

/// The three functions declared by this header. `None` is the null pointer.
pub trait RefCountedCApi {
    /// `MEM_RefCountedGetRef`: current reference count, 0 for null.
    fn mem_ref_counted_get_ref(&self, shared: Option<MemTRefCountedObjectPtr>) -> i32;

    /// `MEM_RefCountedIncRef`: increment, returning the new count,
    /// 0 for null.
    fn mem_ref_counted_inc_ref(&mut self, shared: Option<MemTRefCountedObjectPtr>) -> i32;

    /// `MEM_RefCountedDecRef`: decrement, destroying the object when the
    /// count reaches zero; returns the new count, 0 for null/destroyed.
    fn mem_ref_counted_dec_ref(&mut self, shared: Option<MemTRefCountedObjectPtr>) -> i32;
}

/// Minimal registry demonstrating the declared surface: objects are created
/// with count 1 and removed when the count reaches zero.
#[derive(Debug, Default)]
pub struct RefCountedRegistry {
    counts: HashMap<u64, i32>,
    next_id: u64,
}

impl RefCountedRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Create a shared object (count 1) and return its opaque pointer.
    pub fn create(&mut self) -> MemTRefCountedObjectPtr {
        let id = self.next_id;
        self.next_id += 1;
        self.counts.insert(id, 1);
        MemTObjectPtr(id)
    }

    /// Whether the object still exists (count never reached zero).
    pub fn is_alive(&self, shared: MemTRefCountedObjectPtr) -> bool {
        self.counts.contains_key(&shared.0)
    }
}

impl RefCountedCApi for RefCountedRegistry {
    fn mem_ref_counted_get_ref(&self, shared: Option<MemTRefCountedObjectPtr>) -> i32 {
        shared
            .and_then(|ptr| self.counts.get(&ptr.0).copied())
            .unwrap_or(0)
    }

    fn mem_ref_counted_inc_ref(&mut self, shared: Option<MemTRefCountedObjectPtr>) -> i32 {
        let Some(ptr) = shared else { return 0 };
        match self.counts.get_mut(&ptr.0) {
            Some(count) => {
                *count += 1;
                *count
            }
            None => 0,
        }
    }

    fn mem_ref_counted_dec_ref(&mut self, shared: Option<MemTRefCountedObjectPtr>) -> i32 {
        let Some(ptr) = shared else { return 0 };
        match self.counts.get_mut(&ptr.0) {
            Some(count) => {
                *count -= 1;
                let new_count = *count;
                if new_count == 0 {
                    self.counts.remove(&ptr.0);
                }
                new_count
            }
            None => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn null_pointer_yields_zero() {
        let mut registry = RefCountedRegistry::new();
        assert_eq!(registry.mem_ref_counted_get_ref(None), 0);
        assert_eq!(registry.mem_ref_counted_inc_ref(None), 0);
        assert_eq!(registry.mem_ref_counted_dec_ref(None), 0);
    }

    #[test]
    fn lifecycle_through_declared_surface() {
        let mut registry = RefCountedRegistry::new();
        let obj = registry.create();
        assert_eq!(registry.mem_ref_counted_get_ref(Some(obj)), 1);
        assert_eq!(registry.mem_ref_counted_inc_ref(Some(obj)), 2);
        assert_eq!(registry.mem_ref_counted_dec_ref(Some(obj)), 1);
        assert!(registry.is_alive(obj));
        assert_eq!(registry.mem_ref_counted_dec_ref(Some(obj)), 0);
        assert!(!registry.is_alive(obj));
        // Destroyed pointer behaves like null.
        assert_eq!(registry.mem_ref_counted_get_ref(Some(obj)), 0);
        assert_eq!(registry.mem_ref_counted_inc_ref(Some(obj)), 0);
    }
}
