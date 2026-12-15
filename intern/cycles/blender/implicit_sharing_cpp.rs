//! Bridges Cycles implicit sharing to Blender's ref-counted sharing info:
//! acquiring a shared buffer adds a user, releasing removes one and deletes
//! the info when the last user goes away.

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/implicit_sharing.cpp";
pub const ORIGINAL_LINES: u32 = 26;
pub const STATUS: &str = "written-partial: BLI ImplicitSharingInfo is a stand-in counter";

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

/// Stand-in for Blender's implicit-sharing info handle.
#[derive(Debug)]
pub struct ImplicitSharingInfo {
    users: AtomicUsize,
    deleted: AtomicBool,
}

impl ImplicitSharingInfo {
    pub fn new() -> Self {
        Self { users: AtomicUsize::new(1), deleted: AtomicBool::new(false) }
    }
    pub fn add_user(&self) {
        self.users.fetch_add(1, Ordering::SeqCst);
    }
    /// Returns true when this was the last user (info would be deleted).
    pub fn remove_user_and_delete_if_last(&self) -> bool {
        let prev = self.users.fetch_sub(1, Ordering::SeqCst);
        if prev <= 1 {
            self.deleted.store(true, Ordering::SeqCst);
            true
        } else {
            false
        }
    }
    pub fn user_count(&self) -> usize { self.users.load(Ordering::SeqCst) }
    pub fn is_deleted(&self) -> bool { self.deleted.load(Ordering::SeqCst) }
}

impl Default for ImplicitSharingInfo {
    fn default() -> Self { Self::new() }
}

/// Callbacks registered with Cycles by `ccl_implicit_sharing_init`.
#[derive(Clone, Copy, Debug)]
pub struct ImplicitSharingCallbacks {
    pub add_user: fn(&ImplicitSharingInfo),
    pub remove_user: fn(&ImplicitSharingInfo) -> bool,
}

fn add_user(info: &ImplicitSharingInfo) { info.add_user(); }
fn remove_user(info: &ImplicitSharingInfo) -> bool {
    info.remove_user_and_delete_if_last()
}

pub fn ccl_implicit_sharing_init() -> ImplicitSharingCallbacks {
    ImplicitSharingCallbacks { add_user, remove_user }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refcount_lifecycle() {
        let cb = ccl_implicit_sharing_init();
        let info = ImplicitSharingInfo::new();
        (cb.add_user)(&info);
        assert_eq!(info.user_count(), 2);
        assert!(!(cb.remove_user)(&info));
        assert!((cb.remove_user)(&info));
        assert!(info.is_deleted());
    }
}
