//! Rust port of upstream Blender file `source/blender/blenlib/BLI_implicit_sharing.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Copy-on-write sharing info: strong count 1 = mutable, >1 = shared,
//! 0 = expired; weak users keep only the info alive; a version counter
//! detects mutation. Omissions: deletion is via Arc drop instead of the
//! virtual delete_self/delete_data_only protocol; trivial-array helpers
//! operate on Vec<T> instead of raw allocations.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_implicit_sharing.hh";
pub const ORIGINAL_LINES: u32 = 337;
pub const STATUS: &str = "written-partial";

use std::sync::atomic::{AtomicI32, AtomicI64, Ordering};
use std::sync::Arc;

#[derive(Debug)]
pub struct ImplicitSharingInfo {
    strong_users: AtomicI32,
    weak_users: AtomicI32,
    version: AtomicI64,
}
impl Default for ImplicitSharingInfo {
    fn default() -> Self { Self::new() }
}
impl ImplicitSharingInfo {
    pub fn new() -> Self {
        // One strong user; the weak count includes a "fake" user present
        // while any strong user exists (upstream invariant).
        Self { strong_users: AtomicI32::new(1), weak_users: AtomicI32::new(1),
               version: AtomicI64::new(0) }
    }
    pub fn is_mutable(&self) -> bool {
        self.strong_users.load(Ordering::Relaxed) == 1
    }
    pub fn is_expired(&self) -> bool {
        self.strong_users.load(Ordering::Acquire) == 0
    }
    pub fn add_user(&self) {
        debug_assert!(!self.is_expired());
        self.strong_users.fetch_add(1, Ordering::Relaxed);
    }
    /// Weak users keep the info alive but not the data, and (unlike
    /// shared_ptr) can never be upgraded to strong users.
    pub fn add_weak_user(&self) {
        self.weak_users.fetch_add(1, Ordering::Relaxed);
    }
    pub fn tag_ensured_mutable(&self) {
        debug_assert!(self.is_mutable());
        self.version.fetch_add(1, Ordering::AcqRel);
    }
    pub fn version(&self) -> i64 { self.version.load(Ordering::Acquire) }
    pub fn strong_users(&self) -> i32 { self.strong_users.load(Ordering::Acquire) }
    /// Returns true when this was the last strong user (data may be freed;
    /// if weak users remain, the info itself must stay alive).
    pub fn remove_user_and_delete_if_last(&self) -> bool {
        let old = self.strong_users.fetch_sub(1, Ordering::AcqRel);
        debug_assert!(old >= 1);
        if old == 1 {
            // Drop the fake weak user.
            self.remove_weak_user_and_delete_if_last();
            true
        } else {
            false
        }
    }
    /// Returns true when this was the last weak user (info may be freed).
    pub fn remove_weak_user_and_delete_if_last(&self) -> bool {
        let old = self.weak_users.fetch_sub(1, Ordering::AcqRel);
        debug_assert!(old >= 1);
        old == 1
    }
}

/// Embeddable sharing behaviour for a value type (upstream mixin).
pub trait ImplicitSharingMixin {
    fn sharing_info(&self) -> &ImplicitSharingInfo;
    fn is_mutable(&self) -> bool { self.sharing_info().is_mutable() }
}

/// A shared value with its sharing info (upstream ImplicitSharedValue).
/// Data is reset to `T::default()` when only weak users remain, if the
/// caller invokes `delete_data_only`.
pub struct ImplicitSharedValue<T> {
    pub data: T,
    info: ImplicitSharingInfo,
}
impl<T> ImplicitSharedValue<T> {
    pub fn new(data: T) -> Self {
        Self { data, info: ImplicitSharingInfo::new() }
    }
}
impl<T: Default> ImplicitSharedValue<T> {
    pub fn delete_data_only(&mut self) { self.data = T::default(); }
}
impl<T> ImplicitSharingMixin for ImplicitSharedValue<T> {
    fn sharing_info(&self) -> &ImplicitSharingInfo { &self.info }
}

#[derive(Clone, Default)]
pub struct ImplicitSharingInfoAndData {
    pub sharing_info: Option<Arc<ImplicitSharingInfo>>,
    pub data: Option<*const ()>,
}
// SAFETY: the raw pointer is never dereferenced here; it is an opaque
// handle whose lifetime is governed by the sharing info, as upstream.
unsafe impl Send for ImplicitSharingInfoAndData {}
unsafe impl Sync for ImplicitSharingInfoAndData {}

pub mod implicit_sharing {
    use super::*;

    /// Copy a shared pointer, adding a user. Does not free the destination.
    pub fn copy_shared_pointer<T>(src: Option<Arc<T>>) -> Option<Arc<T>> {
        src // Arc clone is the add_user
    }
    /// Remove this reference and clear the pointer.
    pub fn free_shared_data<T>(data: &mut Option<Arc<T>>) {
        *data = None;
    }
    /// Make trivially-copyable data mutable if shared (copy-on-write).
    pub fn make_trivial_data_mutable<T: Copy>(data: &mut Arc<Vec<T>>) -> &mut Vec<T> {
        Arc::make_mut(data)
    }
    /// Resize a shared trivial array; new elements are default-filled
    /// (upstream leaves them uninitialized).
    pub fn resize_trivial_array<T: Copy + Default>(data: &mut Arc<Vec<T>>, new_size: usize) {
        Arc::make_mut(data).resize(new_size, T::default());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts_and_version() {
        let info = ImplicitSharingInfo::new();
        assert!(info.is_mutable());
        info.add_user();
        assert!(!info.is_mutable());
        assert_eq!(info.strong_users(), 2);
        assert!(!info.remove_user_and_delete_if_last());
        assert!(info.is_mutable());
        info.tag_ensured_mutable();
        assert_eq!(info.version(), 1);
        info.add_weak_user();
        assert!(info.remove_user_and_delete_if_last());
        assert!(info.is_expired());
        assert!(info.remove_weak_user_and_delete_if_last());
    }
    #[test]
    fn cow_helpers() {
        let mut data = Arc::new(vec![1, 2, 3]);
        let shared = data.clone();
        implicit_sharing::make_trivial_data_mutable(&mut data).push(4);
        assert_eq!(*shared, vec![1, 2, 3]);
        implicit_sharing::resize_trivial_array(&mut data, 2);
        assert_eq!(*data, vec![1, 2]);
    }
}
