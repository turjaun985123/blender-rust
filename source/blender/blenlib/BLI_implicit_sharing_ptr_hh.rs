//! Rust port of upstream Blender file `source/blender/blenlib/BLI_implicit_sharing_ptr.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Smart pointer managing implicit sharing (embedded refcount upstream).
//! Omissions: backed by Arc/Weak instead of an intrusive count, so weak
//! pointers can be upgraded (upstream forbids it) and `release`/`get`
//! expose Arc identity rather than a raw data pointer.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_implicit_sharing_ptr.hh";
pub const ORIGINAL_LINES: u32 = 262;
pub const STATUS: &str = "written-partial";

use std::sync::{Arc, Weak};

/// Strong sharing pointer; clone adds a user, drop removes one.
/// Data is mutable only through `ensure_mutable_inplace` when unshared.
#[derive(Clone, Debug)]
pub struct ImplicitSharingPtr<T> {
    data: Option<Arc<T>>,
}
impl<T> Default for ImplicitSharingPtr<T> {
    fn default() -> Self { Self { data: None } }
}
impl<T> ImplicitSharingPtr<T> {
    pub fn new(data: T) -> Self { Self { data: Some(Arc::new(data)) } }
    pub fn from_arc(data: Arc<T>) -> Self { Self { data: Some(data) } }
    pub fn null() -> Self { Self::default() }
    pub fn has_value(&self) -> bool { self.data.is_some() }
    pub fn get(&self) -> Option<&T> { self.data.as_deref() }
    /// Identity hash of the shared data (upstream hashes the pointer).
    pub fn hash(&self) -> u64 {
        self.data.as_ref().map_or(0, |d| Arc::as_ptr(d) as u64)
    }
    pub fn reset(&mut self) { self.data = None; }
    /// Give up ownership without removing a user; returns the Arc.
    pub fn release(&mut self) -> Option<Arc<T>> { self.data.take() }
    pub fn weak(&self) -> WeakImplicitSharingPtr<T> {
        WeakImplicitSharingPtr { data: self.data.as_ref().map(Arc::downgrade) }
    }
    pub fn is_mutable(&self) -> bool {
        self.data.as_ref().is_some_and(|d| Arc::strong_count(d) == 1)
    }
}
impl<T: Clone> ImplicitSharingPtr<T> {
    /// Mutable access, copying first when shared (copy-on-write; upstream
    /// calls the value's `copy()`).
    pub fn ensure_mutable_inplace(&mut self) -> &mut T {
        let data = self.data.as_mut().expect("ensure_mutable_inplace on null");
        Arc::make_mut(data)
    }
}
impl<T> std::ops::Deref for ImplicitSharingPtr<T> {
    type Target = T;
    fn deref(&self) -> &T { self.data.as_deref().expect("deref of null ImplicitSharingPtr") }
}
impl<T> PartialEq for ImplicitSharingPtr<T> {
    fn eq(&self, other: &Self) -> bool {
        match (&self.data, &other.data) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        }
    }
}
impl<T> Eq for ImplicitSharingPtr<T> {}

/// Weak sharing pointer: keeps no ownership of the data.
#[derive(Clone, Debug)]
pub struct WeakImplicitSharingPtr<T> {
    data: Option<Weak<T>>,
}
impl<T> Default for WeakImplicitSharingPtr<T> {
    fn default() -> Self { Self { data: None } }
}
impl<T> WeakImplicitSharingPtr<T> {
    pub fn has_value(&self) -> bool { self.data.is_some() }
    pub fn is_expired(&self) -> bool {
        self.data.as_ref().is_none_or(|d| d.strong_count() == 0)
    }
    pub fn reset(&mut self) { self.data = None; }
    pub fn hash(&self) -> u64 {
        self.data.as_ref().map_or(0, |d| d.as_ptr() as u64)
    }
}

/// Sharing info plus type-erased exposed data pointer.
#[derive(Clone, Default)]
pub struct ImplicitSharingPtrAndData {
    pub sharing_info: ImplicitSharingPtr<()>,
    pub data: Option<*const ()>,
}
impl ImplicitSharingPtrAndData {
    pub fn new(sharing_info: ImplicitSharingPtr<()>, data: Option<*const ()>) -> Self {
        Self { sharing_info, data }
    }
    pub fn has_value(&self) -> bool { self.sharing_info.has_value() }
}
// SAFETY: opaque handle, never dereferenced here (as upstream).
unsafe impl Send for ImplicitSharingPtrAndData {}
unsafe impl Sync for ImplicitSharingPtrAndData {}

/// Upstream type trait: true only for the strong pointer type.
pub trait IsImplicitSharingPtrStrong { const VALUE: bool; }
impl<T> IsImplicitSharingPtrStrong for ImplicitSharingPtr<T> { const VALUE: bool = true; }
impl<T> IsImplicitSharingPtrStrong for WeakImplicitSharingPtr<T> { const VALUE: bool = false; }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cow_and_weak() {
        let mut a = ImplicitSharingPtr::new(vec![1, 2]);
        assert!(a.is_mutable());
        let b = a.clone();
        assert!(!a.is_mutable());
        assert_eq!(a, b);
        a.ensure_mutable_inplace().push(3);
        assert_eq!(*a, vec![1, 2, 3]);
        assert_eq!(*b, vec![1, 2]);
        let weak = b.weak();
        assert!(!weak.is_expired());
        drop(b);
        assert!(weak.is_expired());
        assert!(ImplicitSharingPtr::<i32>::null().get().is_none());
    }
}
